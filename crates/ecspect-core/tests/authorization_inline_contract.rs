//! Historical declarations retain their wire shape; explicit empty endpoints refuse.
use ecspect_core::{Error, conversion::AnchoredLinkedRecord};
use serde_json::{Value, json};
fn policy() -> Result<Value, Error> {
    let fixture: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/authorization/fixture.json"
    ))?;
    Ok(fixture["existing_link_attempt"]["linked_records"][0].clone())
}
#[test]
fn historical_pair_declaration_serializes_without_added_keys() -> Result<(), Error> {
    let original = policy()?;
    let decoded: AnchoredLinkedRecord = serde_json::from_value(original.clone())?;
    assert_eq!(serde_json::to_value(decoded)?, original);
    Ok(())
}
#[test]
fn inline_attachment_rejects_explicit_empty_endpoint_keys() -> Result<(), Error> {
    let mut value = policy()?;
    let fields = value
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?;
    fields.remove("owner_endpoint");
    fields.remove("target_endpoint");
    fields.insert(
        "inline_reference".into(),
        json!({
            "source":"event.ecspect.security_control.authorizations.policy_ref",
            "select_alternative":true
        }),
    );
    let decoded: AnchoredLinkedRecord = serde_json::from_value(value.clone())?;
    assert_eq!(serde_json::to_value(decoded)?, value);
    for key in ["owner_endpoint", "target_endpoint"] {
        let mut bad = value.clone();
        bad[key] = json!("");
        assert!(
            serde_json::from_value::<AnchoredLinkedRecord>(bad).is_err(),
            "accepted explicit empty {key}"
        );
    }
    Ok(())
}
