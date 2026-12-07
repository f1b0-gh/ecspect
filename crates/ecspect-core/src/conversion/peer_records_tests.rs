use super::*;
use crate::{catalogue::Catalogue, validation::Selection};
use std::path::PathBuf;

const RAW: &str = r#"{"class_uid":4003,"src_endpoint":{"ip":"2001:0db8:0:0::7","port":50053,"interface_name":"eth0"},
    "dst_endpoint":{"ip":"2001:db8::7","hostname":"ns.example","port":53}}"#;
const CONTEXT: &str = r#"{"@timestamp":"2026-11-20T12:00:00Z",
    "event":{"category":["network"],"dataset":"qualification.dns","kind":"event",
             "sequence":9007199254740993},
    "ecspect":{"class":"dns","activity":"traffic"},"network":{"protocol":"dns"},
    "source":{"ip":"2001:db8::7"}}"#;

#[test]
fn dns_peer_records_construct_replay_and_refuse_conflicts() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let reference = crate::evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/network/dns".into(),
            activity: "traffic".into(),
            profiles: vec!["profiles/network/event_aggregation".into()],
        },
    )?;
    let plan = Prepared::compile(
        &reference,
        "dns_activity",
        &["src_endpoint", "dst_endpoint"],
        &native,
    )?;
    let raw = RawDocument::parse(RAW.as_bytes())?;
    let context = RawDocument::parse(CONTEXT.as_bytes())?;
    let convert = |source: &RawDocument<'_>, context: &RawDocument<'_>| {
        plan.project(source, context, &native)
            .map_err(|reason| Error::Invalid(format!("peer projection refused: {reason:?}")))
    };
    let result = convert(&raw, &context)?;
    let output = RawDocument::parse(result.candidate.as_bytes())?;
    let observed = output.to_value_exact()?;
    let target = &observed["ecspect"]["target"];
    assert_eq!(observed["source"], json!({"ip":"2001:db8::7","port":50053}));
    assert_eq!(
        observed["destination"],
        json!({"ip":"2001:db8::7","domain":"ns.example","port":53})
    );
    assert_eq!(
        target["event"],
        json!({
            "src_endpoint_ref":"/ecspect/target/endpoint_observation/0",
            "dst_endpoint_ref":"/ecspect/target/endpoint_observation/1"
        })
    );
    assert_eq!(
        target["endpoint_observation"],
        json!([
            {"native_scope":"source","source_kind":"network_endpoint","native_ref":"/source",
                "ip_ref":"/source/ip","port_ref":"/source/port"},
            {"native_scope":"destination","source_kind":"network_endpoint","native_ref":"/destination",
                "ip_ref":"/destination/ip","hostname_ref":"/destination/domain","port_ref":"/destination/port"}
        ])
    );
    assert_eq!(result.unconverted, ["/src_endpoint/interface_name"]);
    assert_eq!(result.unrecognized_members, 0);
    assert_eq!(result.pairs.len(), 7);
    assert!(result.candidate.contains("9007199254740993"));
    assert_eq!(convert(&raw, &output)?.candidate, result.candidate);

    let unrelated = RawDocument::parse(br#"{"source":{"ip":"192.0.2.26"}}"#)?;
    assert!(matches!(
        plan.project(&raw, &unrelated, &native),
        Err(Refusal::TargetConflict)
    ));
    for bad in [
        r#"{"class_uid":4003,"src_endpoint":null}"#,
        r#"{"class_uid":4003,"src_endpoint":[{"ip":"192.0.2.1"}]}"#,
        r#"{"class_uid":4003,"src_endpoint":{"ip":"192.0.2.1","port":65536}}"#,
        r#"{"class_uid":4003,"src_endpoint":{"ip":"not-an-ip"}}"#,
        r#"{"class_uid":4003,"src_endpoint":{"port":53}}"#,
        r#"{"class_uid":4003,"src_endpoint":{"uid":"endpoint-without-supported-anchor"}}"#,
        r#"{"class_uid":4001,"src_endpoint":{"ip":"2001:db8::7"}}"#,
    ] {
        let invalid = RawDocument::parse(bad.as_bytes())?;
        assert!(
            matches!(
                plan.project(&invalid, &context, &native),
                Err(Refusal::SourceValue)
            ),
            "{bad}"
        );
    }
    let mut swapped = observed.clone();
    swapped["ecspect"]["target"]["event"]["src_endpoint_ref"] =
        target["event"]["dst_endpoint_ref"].clone();
    let bytes = serde_json::to_vec(&swapped)?;
    let swapped = RawDocument::parse(&bytes)?;
    assert!(matches!(
        plan.project(&raw, &swapped, &native),
        Err(Refusal::TargetConflict)
    ));
    let hostname_only =
        RawDocument::parse(br#"{"class_uid":4003,"src_endpoint":{"hostname":"new.example"}}"#)?;
    assert!(matches!(
        plan.project(&hostname_only, &context, &native),
        Err(Refusal::TargetConflict)
    ));
    assert_eq!(
        context.write_compact()?,
        RawDocument::parse(CONTEXT.as_bytes())?.write_compact()?
    );
    assert_eq!(
        raw.write_compact()?,
        RawDocument::parse(RAW.as_bytes())?.write_compact()?
    );
    Ok(())
}

#[path = "peer_records_registered_tests.rs"]
mod registered;
