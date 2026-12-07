use ecspect_core::{Error, raw_document::RawDocument, validation::SchemaCompiler};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn definition() -> Value {
    json!({"class":"authentication","domain":"identity",
        "compatible_event_category":["authentication"],
        "activities":[{"name":"logon"},{"name":"logoff"}],
        "schema":{"format_version":1,"fields":{"user.name":{"required":true,"cardinality":"scalar"}}}})
}

#[test]
fn event_plan_conjoins_class_activity_category_and_field_constraints() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiler.compile_event(serde_json::from_value(definition())?)?;
    let valid =
        json!({"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root"}});
    let cases = [
        (valid.clone(), true),
        (
            json!({"ecspect":{"class":"authentication","activity":"logoff"},"user":{"name":"root"},"event":{"category":["authentication","network"]}}),
            true,
        ),
        (
            json!({"ecspect":{"class":"authentication","activity":"connect"},"user":{"name":"root"}}),
            false,
        ),
        (
            json!({"ecspect":{"class":"network","activity":"logon"},"user":{"name":"root"}}),
            false,
        ),
        (
            json!({"ecspect":{"class":"authentication"},"user":{"name":"root"}}),
            false,
        ),
        (
            json!({"ecspect":{"class":"authentication","activity":"logon"}}),
            false,
        ),
        (
            json!({"ecspect.class":"authentication","ecspect.activity":"logon","user":{"name":"root"}}),
            false,
        ),
        (
            json!({"ecspect":{"class":["authentication"],"activity":"logon"},"user":{"name":"root"}}),
            false,
        ),
    ];
    for (event, accepted) in cases {
        let bytes = serde_json::to_vec(&event)?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&bytes)?).is_empty(),
            accepted,
            "{event}"
        );
    }
    for category in [
        json!([]),
        json!(["network"]),
        json!(["authentication", "invented"]),
        json!("authentication"),
        Value::Null,
    ] {
        let mut event = valid.clone();
        event["event"] = json!({"category":category});
        let bytes = serde_json::to_vec(&event)?;
        assert!(
            !plan.validate(&RawDocument::parse(&bytes)?).is_empty(),
            "{event}"
        );
    }
    Ok(())
}

#[test]
fn event_plan_refuses_invalid_metadata_before_admitting_events() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for (key, value) in [
        ("domain", json!("invented")),
        ("class", json!("_invalid")),
        ("compatible_event_category", json!([])),
        ("compatible_event_category", json!(["invented"])),
        ("activities", json!([{"name":"logon"},{"name":"logon"}])),
        ("activities", json!([])),
    ] {
        let mut source = definition();
        source[key] = value;
        assert!(
            compiler
                .compile_event(serde_json::from_value(source)?)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn repeated_compatible_categories_preserve_the_same_admitted_domain() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let mut source = definition();
    source["compatible_event_category"] = json!(["authentication", "authentication"]);
    let plan = compiler.compile_event(serde_json::from_value(source)?)?;
    assert!(plan.validate_raw(br#"{"ecspect":{"class":"authentication","activity":"logon"},"user":{"name":"root"},"event":{"category":["authentication"]}}"#)?.is_empty());
    Ok(())
}
