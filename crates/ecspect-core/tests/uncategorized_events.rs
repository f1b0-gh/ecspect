//! Explicit authoring exceptions retain the native ECS category vocabulary.
use ecspect_core::{Error, validation::SchemaCompiler};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn declaration() -> Value {
    json!({"class":"source_observation","domain":"endpoint",
        "compatible_event_category":[],
        "uncategorized_reason":"No ECS category describes these source observations.",
        "activities":[{"name":"capture"},{"name":"record"}]})
}

#[test]
fn justified_uncategorized_events_keep_ecs_vocabulary_and_classification() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiler.compile_event(serde_json::from_value(declaration())?)?;
    let base = json!({"ecspect":{"class":"source_observation","activity":"capture"}});
    for (category, accepted) in [
        (None, true),
        (Some(json!([])), true),
        (Some(json!(["network"])), true),
        (Some(json!(["network", "invented"])), false),
        (Some(json!("network")), false),
        (Some(json!(null)), false),
        (Some(json!([42])), false),
        (Some(json!([null])), false),
    ] {
        let mut input = base.clone();
        if let Some(value) = category {
            input["event"]["category"] = value;
        }
        assert_eq!(
            plan.validate_raw(&serde_json::to_vec(&input)?)?.is_empty(),
            accepted,
            "{input}"
        );
    }
    for input in [
        json!({}),
        json!({"ecspect":{"class":"wrong","activity":"capture"}}),
        json!({"ecspect":{"class":"source_observation","activity":"unknown"}}),
        json!({"ecspect":{"class":"source_observation"}}),
    ] {
        assert!(!plan.validate_raw(&serde_json::to_vec(&input)?)?.is_empty());
    }
    Ok(())
}

#[test]
fn category_exception_is_explicit_bounded_and_not_contradictory() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let rejected = |value: Value| -> bool {
        match serde_json::from_value(value) {
            Ok(event) => compiler.compile_event(event).is_err(),
            Err(_) => true,
        }
    };
    for reason in [
        json!(null),
        json!(false),
        json!({}),
        json!(""),
        json!("   "),
        json!("reason\nwith control"),
        json!("reason\u{007f}"),
        json!("x".repeat(1025)),
        json!("é".repeat(513)),
    ] {
        let mut value = declaration();
        value["uncategorized_reason"] = reason;
        assert!(rejected(value));
    }
    let mut missing = declaration();
    missing
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture declaration".into()))?
        .remove("uncategorized_reason");
    assert!(rejected(missing));
    let mut contradictory = declaration();
    contradictory["compatible_event_category"] = json!(["network"]);
    assert!(rejected(contradictory));
    for reason in ["x".repeat(1024), "é".repeat(512)] {
        let mut value = declaration();
        value["uncategorized_reason"] = json!(reason);
        compiler.compile_event(serde_json::from_value(value)?)?;
    }
    Ok(())
}

#[test]
fn ordinary_categories_retain_their_existing_constraints() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let value = json!({"class":"ordinary","domain":"network",
        "compatible_event_category":["network"],"activities":[{"name":"connect"}]});
    let plan = compiler.compile_event(serde_json::from_value(value)?)?;
    for (category, accepted) in [
        (json!(["network"]), true),
        (json!([]), false),
        (json!(["process"]), false),
    ] {
        let input = json!({"ecspect":{"class":"ordinary","activity":"connect"},"event":{"category":category}});
        assert_eq!(
            plan.validate_raw(&serde_json::to_vec(&input)?)?.is_empty(),
            accepted
        );
    }
    Ok(())
}

#[test]
fn category_exception_preserves_explicit_flat_compatibility_and_exact_numbers() -> Result<(), Error>
{
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let mut value = declaration();
    value["schema"] = json!({"format_version":1,"fields":{"process.pid":{"cardinality":"scalar"}}});
    let plan = compiler.compile_event(serde_json::from_value(value)?)?;
    let policy = plan.flat_key_policy()?;
    let raw = br#"{"ecspect.class":"source_observation","ecspect.activity":"capture","event.category":[],"process.pid":9007199254740993}"#;
    assert!(
        !plan.validate_raw(raw)?.is_empty(),
        "flat adaptation must remain explicit"
    );
    let adapted = policy.adapt(raw)?;
    assert!(plan.validate(adapted.document()).is_empty());
    assert!(
        adapted
            .document()
            .write_compact()?
            .contains("9007199254740993")
    );
    let invalid = policy.adapt(br#"{"ecspect.class":"source_observation","ecspect.activity":"capture","event.category":["invented"]}"#)?;
    assert!(!plan.validate(invalid.document()).is_empty());
    assert!(policy.adapt(br#"{"ecspect.class":"source_observation","ecspect":{"class":"source_observation"}}"#).is_err());
    Ok(())
}
