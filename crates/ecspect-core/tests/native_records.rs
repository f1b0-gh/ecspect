use ecspect_core::{Error, validation::SchemaCompiler};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn unclassified_record_preserves_action_without_inventing_classification() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiler.compile_record(serde_json::from_value(json!({
        "record":"observed_action","schema":{"format_version":1,"fields":{
            "event.action":{"required":true,"cardinality":"scalar"},
            "message":{"cardinality":"scalar"}
        }}
    }))?)?;
    assert!(
        plan.validate_raw(br#"{"event":{"action":"vendor.action.unknown"},"message":"original"}"#)?
            .is_empty()
    );
    for raw in [
        r#"{"event":{"action":"connect"},"ecspect":{"class":"authentication"}}"#,
        r#"{"event":{"action":"connect"},"ecspect":{"activity":"logon"}}"#,
        r#"{"event":{"action":"connect"},"ecspect":{"class.hidden":"authentication"}}"#,
        r#"{"event":{"action":"connect"},"ecspect.class":"authentication"}"#,
        r#"{"event":{"action":"connect"},"ecspect.activity.hidden":"logon"}"#,
        r#"{"event":{"action":"connect"},"ecspect":null}"#,
        r#"{"message":"original"}"#,
    ] {
        assert!(!plan.validate_raw(raw.as_bytes())?.is_empty(), "{raw}");
    }
    // The historical Rust matcher treats $ as the actual end of the key.
    // These are distinct names, not the reserved class/activity properties.
    for raw in [
        r#"{"event":{"action":"connect"},"ecspect.class\n":null}"#,
        r#"{"event":{"action":"connect"},"ecspect":{"activity\n":null}}"#,
    ] {
        assert!(plan.validate_raw(raw.as_bytes())?.is_empty(), "{raw}");
    }
    assert!(
        plan.validate_raw(br#"{"event":{"action":"connect","action":"disconnect"}}"#)
            .is_err()
    );
    Ok(())
}

#[test]
fn unclassified_record_rejects_invalid_identity_and_class_rules() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for source in [
        json!({"record":"Invalid Name","schema":{"format_version":1}}),
        json!({"record":"action","schema":{"format_version":1,"fields":{"ecspect.class":{"required":true}}}}),
        json!({"record":"action","schema":{"format_version":1,"fields":{"ecspect.activity":{"required":true}}}}),
    ] {
        assert!(
            compiler
                .compile_record(serde_json::from_value(source)?)
                .is_err()
        );
    }
    assert!(
        compiler
            .compile_record(serde_json::from_value(json!({
            "record":"_legacy_name","schema":{"format_version":1,"fields":{"message":{}}}
            }))?)
            .is_ok()
    );
    Ok(())
}
