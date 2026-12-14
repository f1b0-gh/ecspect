use super::{Kind, Rule};
use crate::{Error, raw_document::RawDocument};
use serde_json::{Value, json};

fn rule() -> Result<Rule, Error> {
    let declaration: Value =
        serde_json::from_str(include_str!(env!("ECSPECT_TEST_DHCP_RELAY_RULE")))?;
    Rule::compile(&declaration["values"]["type_id"])
}

#[test]
fn keeps_a_reported_label_independent_of_the_known_code() -> Result<(), Error> {
    let rule = rule()?;
    let raw = RawDocument::parse(br#"{"type_id":2,"type":"Vendor wireless adapter"}"#)?;
    let ty = rule
        .read(raw.root())
        .map_err(|error| Error::Invalid(format!("{error:?}")))?;
    assert!(matches!(ty.kind, Some(Kind::Known("wireless"))));
    assert_eq!(ty.label, Some("Vendor wireless adapter"));
    Ok(())
}

#[test]
fn distinguishes_absent_reserved_and_unrecognized_exact_codes() -> Result<(), Error> {
    let rule = rule()?;
    let read = |raw: &[u8]| -> Result<(Option<u64>, Option<String>), Error> {
        let document = RawDocument::parse(raw)?;
        let ty = rule
            .read(document.root())
            .map_err(|error| Error::Invalid(format!("{error:?}")))?;
        Ok(match ty.kind {
            Some(Kind::Reserved(value)) => (Some(value), None),
            Some(Kind::Unrecognized(value)) => (None, Some(value.canonical_token())),
            _ => (None, None),
        })
    };
    assert_eq!(read(br"{}")?, (None, None));
    assert_eq!(read(br#"{"type_id":0}"#)?, (Some(0), None));
    assert_eq!(read(br#"{"type_id":99}"#)?, (Some(99), None));
    assert_eq!(
        read(br#"{"type_id":18446744073709551616}"#)?,
        (None, Some("18446744073709551616e0".into()))
    );
    for raw in [
        br#"{"type_id":2.5}"#.as_slice(),
        br#"{"type":null}"#.as_slice(),
    ] {
        assert!(rule.read(RawDocument::parse(raw)?.root()).is_err());
    }
    Ok(())
}

#[test]
fn rule_refuses_incomplete_or_conflated_domains() -> Result<(), Error> {
    let native: Value = serde_json::from_str(include_str!(env!("ECSPECT_TEST_DHCP_RELAY_RULE")))?;
    let mut invalid = native["values"]["type_id"].clone();
    invalid["known"]["4"] = json!("wireless");
    assert!(Rule::compile(&invalid).is_err());
    invalid = native["values"]["type_id"].clone();
    invalid["unresolved"]["values"] = json!([0, 4]);
    assert!(Rule::compile(&invalid).is_err());
    Ok(())
}
