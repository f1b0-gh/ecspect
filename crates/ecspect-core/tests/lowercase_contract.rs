//! Public typed conversion contract.
use ecspect_core::{Error, conversion::Rule};
use serde_json::json;

#[test]
fn lowercase_operation_is_explicit_and_retains_source_and_target_authority() -> Result<(), Error> {
    let rule: Rule = serde_json::from_value(json!({
        "operation":"lowercase_string", "source_field":"app_name",
        "target_path":"network.application", "meaning":"Network application, normalized to lowercase."
    }))?;
    assert_eq!(rule.source_fields().collect::<Vec<_>>(), ["app_name"]);
    assert_eq!(
        rule.targets().collect::<Vec<_>>(),
        [("network.application", "keyword")]
    );
    assert_eq!(rule.target_object(), None);
    assert_eq!(serde_json::to_value(rule.operation())?, "lowercase_string");
    assert_eq!(
        rule.meaning(),
        "Network application, normalized to lowercase."
    );
    Ok(())
}

#[test]
fn malformed_lowercase_operands_are_refused() -> Result<(), Error> {
    let base = json!({"operation":"lowercase_string","source_field":"app_name",
        "target_path":"network.application","meaning":"Network application."});
    let _: Rule = serde_json::from_value(base.clone())?;
    for (key, value) in [
        ("target_path", json!([])),
        ("source_field", json!(null)),
        ("meaning", json!(42)),
        ("trim", json!(true)),
        ("locale", json!("tr")),
    ] {
        let mut malformed = base.clone();
        malformed[key] = value;
        assert!(serde_json::from_value::<Rule>(malformed).is_err());
    }
    Ok(())
}
