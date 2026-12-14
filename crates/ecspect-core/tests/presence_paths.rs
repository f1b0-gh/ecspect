use ecspect_core::{
    Error,
    model::fields::FieldSchema,
    raw_document::RawDocument,
    validation::{SchemaCompiler, SchemaPlan},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn schema(nested: bool) -> Value {
    let fields = if nested {
        json!({"process":{"cardinality":"scalar","fields":{
            "pid":{"cardinality":"scalar"},"name":{"cardinality":"scalar"}}},
            "event.action":{"cardinality":"scalar"},"event.reason":{"cardinality":"scalar"}})
    } else {
        json!({"process.pid":{"cardinality":"scalar"},"process.name":{"cardinality":"scalar"},
            "event.action":{"cardinality":"scalar"},"event.reason":{"cardinality":"scalar"}})
    };
    json!({"format_version":1,"fields":fields,
        "any_of":[["process.pid"],["process.name"]],
        "one_of":[["process.pid"],["process.name"]],
        "not_together":[["process.pid","event.reason"]],
        "dependent_any_of":{"event.action":[["process.pid"]],"process.pid":[["event.action"]]}})
}

fn compile(value: Value) -> Result<SchemaPlan, Error> {
    let declaration: FieldSchema = serde_json::from_value(value)?;
    SchemaCompiler::new(BTreeMap::new())?.compile(declaration)
}

#[test]
fn scalar_owner_paths_keep_all_presence_group_verdicts() -> Result<(), Error> {
    let flat = compile(schema(false))?;
    let nested = compile(schema(true))?;
    for (raw, accepted) in [
        (r#"{"process":{"pid":42},"event":{"action":"start"}}"#, true),
        (r#"{"process":{"name":"curl"}}"#, true),
        (r#"{}"#, false),
        (r#"{"process":{"pid":42}}"#, false),
        (
            r#"{"process":{"name":"curl"},"event":{"action":"start"}}"#,
            false,
        ),
        (
            r#"{"process":{"pid":42,"name":"curl"},"event":{"action":"start"}}"#,
            false,
        ),
        (
            r#"{"process":{"pid":42},"event":{"action":"start","reason":"unexpected"}}"#,
            false,
        ),
        (
            r#"{"process":{"pid":null},"event":{"action":"start"}}"#,
            false,
        ),
        (
            r#"{"process":{"pid":9223372036854775808},"event":{"action":"start"}}"#,
            false,
        ),
    ] {
        let document = RawDocument::parse(raw.as_bytes())?;
        let before = flat.validate(&document);
        let after = nested.validate(&document);
        assert_eq!(before.is_empty(), accepted, "flat: {raw}: {before:?}");
        assert_eq!(after.is_empty(), accepted, "nested: {raw}: {after:?}");
        let codes = |diagnostics: &[ecspect_core::validation::Diagnostic]| {
            diagnostics
                .iter()
                .map(|d| (d.code, d.path.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            codes(&before),
            codes(&after),
            "same field/group diagnostics: {raw}"
        );
    }
    let exported: Value = serde_json::from_str(&nested.export_json_schema()?)?;
    assert!(exported.is_object());
    Ok(())
}

#[test]
fn presence_paths_resolve_multiple_common_scalar_owners() -> Result<(), Error> {
    let plan = compile(json!({"format_version":1,"fields":{
        "process":{"cardinality":"scalar","fields":{
            "parent":{"cardinality":"scalar","fields":{"pid":{"cardinality":"scalar"}}}}}},
        "any_of":[["process.parent.pid"]]}))?;
    assert!(
        plan.validate(&RawDocument::parse(
            br#"{"process":{"parent":{"pid":9007199254740993}}}"#
        )?)
        .is_empty()
    );
    assert!(
        !plan
            .validate(&RawDocument::parse(br#"{"process":{"parent":{}}}"#)?)
            .is_empty()
    );
    Ok(())
}

#[test]
fn presence_paths_refuse_array_conditional_opaque_and_missing_owners() -> Result<(), Error> {
    for owner in [
        json!({"cardinality":"array","fields":{"pid":{"cardinality":"scalar"}}}),
        json!({"cardinality":"native","fields":{"pid":{"cardinality":"scalar"}}}),
        json!({"cardinality":"scalar","fields":{"name":{"cardinality":"scalar"}},
            "variant":{"field":"name","cases":{"curl":{"fields":{"pid":{"cardinality":"scalar"}}}}}}),
        json!({"cardinality":"scalar","raw_type":"object","fields":{"pid":{"cardinality":"scalar"}}}),
        json!({"cardinality":"scalar","fields":{"name":{"cardinality":"scalar"}}}),
    ] {
        assert!(
            compile(json!({"format_version":1,"fields":{"process":owner},
            "any_of":[["process.pid"]]}))
            .is_err()
        );
    }
    for group in [json!([]), json!(["process.pid", "process.pid"])] {
        let mut declaration = schema(true);
        declaration["any_of"] = json!([group]);
        assert!(compile(declaration).is_err());
    }
    Ok(())
}
