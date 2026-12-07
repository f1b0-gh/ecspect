use ecspect_core::{Error, conversion::ReferenceTextRoute};
use serde_json::json;

#[test]
fn local_route_can_explicitly_refuse_unrepresentable_source_identities() -> Result<(), Error> {
    let value = json!({"source_identity":"selected_object", "anchor":"ecspect.target.query_info_observation",
        "links":[],"owner_field":"statement", "identity":[{"source_field":"name","links":[{
            "binding":"query_info_query_action_name","reference":"name_ref","owner":"event",
            "field":"action","scope":null}]}], "forbidden_source_fields":["uid","uid_numeric"]});
    let parsed: ReferenceTextRoute = serde_json::from_value(value.clone())?;
    assert_eq!(serde_json::to_value(parsed)?, value);
    Ok(())
}

#[test]
fn legacy_route_does_not_gain_an_empty_refusal_clause() -> Result<(), Error> {
    let value = json!({"anchor":"owner","links":[],"identity":[]});
    let parsed: ReferenceTextRoute = serde_json::from_value(value.clone())?;
    assert_eq!(serde_json::to_value(parsed)?, value);
    Ok(())
}
