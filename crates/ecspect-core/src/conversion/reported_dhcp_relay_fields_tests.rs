use super::{AddressReferences, Fields};
use crate::{Error, conversion::Refusal, raw_document::RawDocument};
use serde_json::{Value, json};

fn fields() -> Result<Fields, Error> {
    let rule: Value = serde_json::from_str(include_str!(env!("ECSPECT_TEST_DHCP_RELAY_RULE")))?;
    Fields::compile(&rule)
}

#[test]
fn renders_one_interface_with_exact_facts_and_relative_references() -> Result<(), Error> {
    let fields = fields()?;
    let source = RawDocument::parse(
        br#"{"uid":"relay","uid_numeric":-9223372036854775808,
        "name":"relay-iface","ip":"2001:0db8::1","hostname":"relay.example.",
        "mac":"00:80:41-21:5A:AA","namespace":"site/a","subnet_prefix":9223372036854775808,
        "type_id":4,"type":"Vendor", "open_ports":[{"port":67,"protocol_num":17}],
        "x/y":true}"#,
    )?;
    let address = fields.addresses(source.root()).map_err(refusal)?;
    assert_eq!(address.ip.as_deref(), Some("2001:db8::1"));
    assert_eq!(address.hostname, Some("relay.example."));
    let output = fields
        .render(
            source.root(),
            ("/relay", "/entity/target/1"),
            AddressReferences {
                ip: Some("/related/2/ip/0"),
                hostname: Some("/related/2/hosts/0"),
            },
            &mut 16384,
        )
        .map_err(refusal)?;
    assert_eq!(
        output.interface,
        json!({
            "id":"relay","name":"relay-iface","sub_type":"tunnel",
            "raw":{"uid_numeric":i64::MIN},
            "ecspect":{"context":{"role":"network_interface"},"network_interface":{
                "mac":"00:80:41-21:5A:AA","namespace":"site/a",
                "subnet_prefix_decimal":"9223372036854775808",
                "source":{"uid_ref":"/entity/target/1/id","name_ref":"/entity/target/1/name",
                    "ip_ref":"/related/2/ip/0","hostname_ref":"/related/2/hosts/0",
                    "type_kind_ref":"/entity/target/1/sub_type","reported_type":"Vendor"},
                "open_ports":[{"port":67,"protocol_num":17}],
            }},
        })
    );
    assert_eq!(output.unconverted, ["/relay/x~1y"]);
    assert!(output.fields.contains(&(
        "/relay/type".into(),
        "/entity/target/1/ecspect/network_interface/source/reported_type".into()
    )));
    assert!(
        output
            .fields
            .contains(&("/relay/ip".into(), "/related/2/ip/0".into()))
    );
    assert!(!output.empty_ports);
    Ok(())
}

#[test]
fn absence_and_unknown_codes_remain_auditable() -> Result<(), Error> {
    let fields = fields()?;
    let source = RawDocument::parse(br#"{"uid":"relay","type_id":99,"open_ports":[]}"#)?;
    let output = fields
        .render(
            source.root(),
            ("/relay", "/entity/target"),
            AddressReferences {
                ip: None,
                hostname: None,
            },
            &mut 8192,
        )
        .map_err(refusal)?;
    assert!(output.empty_ports);
    assert_eq!(output.unconverted, ["/relay/type_id"]);
    assert!(output.interface["sub_type"].is_null());
    let source = RawDocument::parse(br#"{"name":"relay","type_id":99,"type":"Other"}"#)?;
    let output = fields
        .render(
            source.root(),
            ("/relay", "/entity/target"),
            AddressReferences {
                ip: None,
                hostname: None,
            },
            &mut 8192,
        )
        .map_err(refusal)?;
    assert_eq!(output.interface["sub_type"], "Other");
    assert_eq!(
        output
            .interface
            .pointer("/ecspect/network_interface/source/type_unmapped_code"),
        Some(&json!(99))
    );
    assert!(output.unconverted.is_empty());
    Ok(())
}

#[test]
fn rejects_malformed_unwitnessed_and_oversized_sources_without_spending_budget() -> Result<(), Error>
{
    let fields = fields()?;
    for (input, failure) in [
        (br#"{"open_ports":[]}"#.as_slice(), "SourceValue"),
        (
            br#"{"name":"relay","uid_numeric":3}"#.as_slice(),
            "SourceValue",
        ),
        (br#"{"ip":"192.0.2.2"}"#.as_slice(), "Association"),
        (br#"{"mac":"00:broken"}"#.as_slice(), "SourceValue"),
        (
            br#"{"uid":"a","subnet_prefix":1e1000000000}"#.as_slice(),
            "OutputLimit",
        ),
    ] {
        let doc = RawDocument::parse(input)?;
        let mut budget = 8192;
        let result = fields.render(
            doc.root(),
            ("/relay", "/entity/target"),
            AddressReferences {
                ip: None,
                hostname: None,
            },
            &mut budget,
        );
        assert_eq!(
            result.err().map(|error| format!("{error:?}")).as_deref(),
            Some(failure)
        );
        assert_eq!(budget, 8192);
    }
    Ok(())
}

fn refusal(error: Refusal) -> Error {
    Error::Invalid(format!("{error:?}"))
}
