//! Delivery gap witness: native selection admission must not certify malformed
//! additional ECS fields merely because they are absent from its declarations.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    model::fields::FieldSchema,
    raw_document::RawDocument,
    validation::{SchemaCompiler, Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf};

fn add_fields(target: &mut Value, additions: Value) -> Result<(), Error> {
    let object = additions
        .as_object()
        .ok_or_else(|| Error::Invalid("fixture additions must be an object".into()))?;
    let target = target
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture owner must be an object".into()))?;
    for (key, value) in object {
        if let Some(existing) = target.get_mut(key) {
            add_fields(existing, value.clone())?;
        } else {
            target.insert(key.clone(), value.clone());
        }
    }
    Ok(())
}

#[test]
fn additional_ecs_fields_keep_their_native_domain_during_selection_admission() -> Result<(), Error>
{
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let selection: Selection = serde_json::from_value(json!({
        "kind":"event", "definition":"events/endpoint/process",
        "activity":"terminate", "profiles":[]
    }))?;
    let mut plans = ValidationPlan::compile_many(&Catalogue::load(&root)?, &[selection])?;
    let plan = plans
        .pop()
        .ok_or_else(|| Error::Invalid("missing selection plan".into()))?;
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let base = json!({
        "@timestamp":"2026-11-24T10:00:00Z",
        "event":{"kind":"event","category":["process"],"dataset":"qualification.extra_ecs"},
        "ecspect":{"class":"process","activity":"terminate"},
        "process":{"entity_id":"independent-process","pid":42}
    });
    assert!(
        plan.validate_raw(&serde_json::to_vec(&base)?)?
            .structure_valid()
    );
    let cases = [
        (
            "event.id",
            r#"{"event":{"id":"event-1"}}"#,
            r#"{"event":{"id":42}}"#,
        ),
        (
            "source.ip",
            r#"{"source":{"ip":"192.0.2.1"}}"#,
            r#"{"source":{"ip":"999.1.2.3"}}"#,
        ),
        (
            "network.bytes",
            r#"{"network":{"bytes":9007199254740993}}"#,
            r#"{"network":{"bytes":1.5}}"#,
        ),
        (
            "file.size",
            r#"{"file":{"size":9223372036854775807}}"#,
            r#"{"file":{"size":9223372036854775808}}"#,
        ),
        (
            "process.pe.imphash",
            r#"{"process":{"pe":{"imphash":"example-hash"}}}"#,
            r#"{"process":{"pe":{"imphash":42}}}"#,
        ),
        (
            "url.port",
            r#"{"url":{"port":443}}"#,
            r#"{"url":{"port":"443"}}"#,
        ),
    ];
    let mut admitted_invalid = Vec::new();
    for (field, good, bad) in cases {
        // Independently establish the actual reference-backed domain, so the
        // witness cannot fail just because a guessed ECS type was wrong.
        let schema: FieldSchema = serde_json::from_value(json!({
            "format_version":1,"fields":{field:{"required":true,"cardinality":"scalar"}}
        }))?;
        let declared = compiler.compile(schema)?;
        assert!(
            declared
                .validate(&RawDocument::parse(good.as_bytes())?)
                .is_empty(),
            "valid domain: {field}"
        );
        let direct = declared.validate(&RawDocument::parse(bad.as_bytes())?);
        assert!(!direct.is_empty(), "invalid domain control: {field}");
        let mut good_event = base.clone();
        add_fields(&mut good_event, serde_json::from_str(good)?)?;
        let accepted = plan.validate_raw(&serde_json::to_vec(&good_event)?)?;
        assert!(
            accepted.structure_valid(),
            "valid additional field {field}: {accepted:?}"
        );
        let mut bad_event = base.clone();
        add_fields(&mut bad_event, serde_json::from_str(bad)?)?;
        let raw = serde_json::to_vec(&bad_event)?;
        let before = raw.clone();
        let report = plan.validate_raw(&raw)?;
        assert_eq!(raw, before);
        if report.structure_valid() {
            admitted_invalid.push(json!({
                "field":field,"source":bad_event,"declared_diagnostics":direct,
                "selection_report":report
            }));
        }
    }
    println!("six positive selection cases and twelve direct domain controls checked");
    assert!(
        admitted_invalid.is_empty(),
        "extra ECS fields admitted despite invalid native domains: {admitted_invalid:?}"
    );
    Ok(())
}
