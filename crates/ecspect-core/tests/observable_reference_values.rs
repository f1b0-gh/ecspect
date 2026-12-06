use ecspect_core::{
    Error,
    model::{definitions::EventSchema, observables::ObservableCatalogue},
    observables::{Compiler, Plan},
    raw_document::RawDocument,
    validation::{ReferencePlan, SchemaCompiler},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
const ID: &str = "events/identity/authentication";

fn event(schema: Value) -> Result<EventSchema, Error> {
    Ok(serde_json::from_value(
        json!({"class":"authentication","domain":"identity",
        "compatible_event_category":["authentication"],"activities":[{"name":"logon"}],"schema":schema}),
    )?)
}
fn selected(
    native: &SchemaCompiler,
    schema: Value,
    input: &str,
    target: &str,
    kind: &str,
) -> Result<Plan, Error> {
    let mut compiler = Compiler::new(native);
    compiler.add_reference_context(ID, event(schema)?)?;
    let (owner, _) = input
        .rsplit_once('.')
        .ok_or_else(|| Error::Invalid("fixture input".into()))?;
    let declarations: ObservableCatalogue =
        serde_json::from_value(json!({"format_version":1,"observables":{
            "selected":{"value_type":kind,"fields":[{"path":input,"owner":owner,"selector":{
                "kind":"reference","schema":ID,"binding":"selected","target":target
            }}]}
        }}))?;
    compiler
        .compile(&declarations)
        .map_err(|f| Error::Invalid(format!("{f:?}")))
}
fn reader<'a>(plan: &'a Plan, target: &str) -> Result<&'a ReferencePlan, Error> {
    plan.reference(ID, "selected", target)
        .ok_or_else(|| Error::Invalid("reader absent".into()))
}

#[test]
fn reference_values_keep_exact_tokens_and_only_check_selected_contract() -> Result<(), Error> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let plan = selected(
        &native,
        json!({"format_version":1,"fields":{
        "related.user":{"cardinality":"array"},"process.pid":{"cardinality":"array"},
        "user.name":{"required":true,"cardinality":"scalar"}
    },"record_references":{"selected":{"source":"related.user","target":{"root":"process.pid","value_type":"number"}}}}),
        "related.user",
        "process.pid",
        "integer",
    )?;
    let document=RawDocument::parse(br#"{"related":{"user":["/process/pid/1","/process/pid/0","/process/pid/1","/process/pid/00"]},"process":{"pid":[9007199254740993,9007199254740995.0]},"opaque":1e400}"#)?;
    let result = reader(&plan, "process.pid")?.evaluate(&document);
    assert_eq!(result.values.len(), 3);
    assert_eq!(
        result
            .values
            .iter()
            .map(|v| v.value.number_token())
            .collect::<Vec<_>>(),
        vec![
            Some("9007199254740995.0"),
            Some("9007199254740993"),
            Some("9007199254740995.0")
        ]
    );
    assert_eq!(
        result
            .values
            .iter()
            .map(|v| v.source.as_str())
            .collect::<Vec<_>>(),
        vec!["/related/user/0", "/related/user/1", "/related/user/2"]
    );
    assert_eq!(result.diagnostics.len(), 1);
    assert_eq!(result.diagnostics[0].path, "/related/user/3");
    Ok(())
}

#[test]
fn object_reference_projection_requires_selected_occurrence_and_required_fact() -> Result<(), Error>
{
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let plan = selected(
        &native,
        json!({"format_version":1,"fields":{
        "related.user":{"cardinality":"array"},"user":{"cardinality":"array","fields":{"name":{}}}
    },"record_references":{"selected":{"source":"related.user","target":"user","requires":["name"]}}}),
        "related.user",
        "user.name",
        "string",
    )?;
    let document=RawDocument::parse(br#"{"related":{"user":["/user/0","/user/1","/user/2","/user/3"]},"user":[{"name":"Alice"},{"name":["Bob"]},{},{"name":""}]}"#)?;
    let result = reader(&plan, "user.name")?.evaluate(&document);
    assert_eq!(
        result
            .values
            .iter()
            .map(|v| (v.target.as_str(), v.value.string()))
            .collect::<Vec<_>>(),
        vec![("/user/0/name", Some("Alice")), ("/user/3/name", Some(""))]
    );
    assert_eq!(result.diagnostics.len(), 2);
    for raw in [b"null".as_slice(), b"[]", br#"{"related":{"user":null}}"#] {
        let document = RawDocument::parse(raw)?;
        let result = reader(&plan, "user.name")?.evaluate(&document);
        assert!(result.values.is_empty());
        assert!(!result.diagnostics.is_empty());
    }
    Ok(())
}

#[test]
fn reference_projection_obeys_native_target_variant() -> Result<(), Error> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let plan = selected(
        &native,
        json!({"format_version":1,"fields":{
        "related.user":{"cardinality":"array"},
        "file":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"},"name":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"file":{},"dir":{}}}}
    },"record_references":{"selected":{"source":"related.user","target":{"root":"file","variant":"file","descend":[{"field":"name"}],"value_type":"string"}}}}),
        "related.user",
        "file.name",
        "string",
    )?;
    let document=RawDocument::parse(br#"{"related":{"user":["/file/0/name","/file/1/name","/file/2/name"]},"file":[{"type":"file","name":"a"},{"type":"dir","name":"b"},{"name":"c"}]}"#)?;
    let result = reader(&plan, "file.name")?.evaluate(&document);
    assert_eq!(result.values.len(), 1);
    assert_eq!(result.values[0].value.string(), Some("a"));
    assert_eq!(result.diagnostics.len(), 2);
    Ok(())
}

#[test]
fn reference_projection_obeys_exact_numeric_predicate() -> Result<(), Error> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let plan = selected(
        &native,
        json!({"format_version":1,"fields":{
            "related.user":{"cardinality":"array"},"process.pid":{"cardinality":"array"}
        },"record_references":{"selected":{"source":"related.user","target":{
            "root":"process.pid","value_type":"number","predicates":{"numeric":"exact_float32_integer"}
        }}}}),
        "related.user",
        "process.pid",
        "integer",
    )?;
    let document = RawDocument::parse(br#"{"related":{"user":["/process/pid/0","/process/pid/1","/process/pid/2"]},"process":{"pid":[16777216,16777217,16777216.0000000000000001]}}"#)?;
    let result = reader(&plan, "process.pid")?.evaluate(&document);
    assert_eq!(result.values.len(), 1);
    assert_eq!(result.values[0].value.number_token(), Some("16777216"));
    assert_eq!(result.diagnostics.len(), 2);
    Ok(())
}

#[test]
fn object_projection_checks_active_field_constraints_without_unrelated_requirements()
-> Result<(), Error> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    for selection in [json!("file"), json!({"cases":["file","dir"]})] {
        let plan = selected(
            &native,
            json!({"format_version":1,"fields":{
            "related.user":{"cardinality":"array"},"process.pid":{"required":true},
            "file":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"},"name":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"file":{"fields":{"name":{"max_length":3}}},"dir":{"forbidden":["name"]}}}}
        },"record_references":{"selected":{"source":"related.user","target":{"root":"file","variant":selection}}}}),
            "related.user",
            "file.name",
            "string",
        )?;
        let document = RawDocument::parse(br#"{"related":{"user":["/file/0","/file/1","/file/2","/file/3"]},"file":[{"type":"file","name":"ok"},{"type":"dir","name":"bad"},{"type":"file","name":"too-long"},{"type":"file","name":["bad"]}]}"#)?;
        let report = reader(&plan, "file.name")?.evaluate(&document);
        assert_eq!(report.values.len(), 1);
        assert_eq!(report.values[0].value.string(), Some("ok"));
        assert_eq!(report.diagnostics.len(), 3);
    }
    Ok(())
}

#[test]
fn invalid_reference_matching_respects_work_limit_and_keeps_ancestor_issues()
-> Result<(), Box<dyn std::error::Error>> {
    use ecspect_core::observables::extract::{ExtractionError, ExtractionLimits};
    let native = SchemaCompiler::new(BTreeMap::new())?;
    let plan = selected(
        &native,
        json!({"format_version":1,"fields":{
        "related.user":{"cardinality":"array"},"process.pid":{"cardinality":"array"}
    },"record_references":{"selected":{"source":"related.user","target":{"root":"process.pid","value_type":"number"}}}}),
        "related.user",
        "process.pid",
        "integer",
    )?;
    let raw =
        serde_json::to_vec(&json!({"related":{"user":vec!["/bad";400]},"process":{"pid":[1]}}))?;
    let document = RawDocument::parse(&raw)?;
    assert!(matches!(
        plan.extract(
            &document,
            &[],
            ExtractionLimits {
                visits: 2000,
                ..Default::default()
            }
        ),
        Err(ExtractionError::Limit("traversal"))
    ));
    let report = plan.extract(&document, &[], Default::default())?;
    assert_eq!(report.diagnostics.len(), 400);
    assert!(report.occurrences.is_empty());
    let document =
        RawDocument::parse(br#"{"related":{"user":"/process/pid/0"},"process":{"pid":[1]}}"#)?;
    let report = plan.extract(&document, &[], Default::default())?;
    assert!(report.occurrences.is_empty());
    assert_eq!(report.diagnostics[0].path, "/related/user");
    Ok(())
}

#[test]
fn object_projection_requires_declared_descendant_and_valid_active_tag() -> Result<(), Error> {
    let native = SchemaCompiler::new(BTreeMap::new())?;
    for fields in [
        json!({"type":{"cardinality":"scalar"}}),
        json!({"type":{"cardinality":"scalar"},"name":{"cardinality":"scalar"}}),
    ] {
        let plan = selected(
            &native,
            json!({"format_version":1,"fields":{
            "related.user":{"cardinality":"array"},"file":{"cardinality":"array","fields":fields,
            "variant":{"field":"type","required":true,"cases":{"file":{}}}}
        },"record_references":{"selected":{"source":"related.user","target":"file"}}}),
            "related.user",
            "file.name",
            "string",
        )?;
        for tag in [json!(null), json!(7), json!("unknown")] {
            let raw = serde_json::to_vec(
                &json!({"related":{"user":["/file/0"]},"file":[{"type":tag,"name":"untrusted"}]}),
            )?;
            let document = RawDocument::parse(&raw)?;
            let report = reader(&plan, "file.name")?.evaluate(&document);
            assert!(report.values.is_empty());
            assert_eq!(report.diagnostics.len(), 1);
            assert_eq!(report.diagnostics[0].code, "reference_projection");
        }
    }
    let plan = selected(
        &native,
        json!({"format_version":1,"fields":{
        "related.user":{"cardinality":"array"},"user":{"cardinality":"array","fields":{"id":{}}}
    },"record_references":{"selected":{"source":"related.user","target":"user"}}}),
        "related.user",
        "user.name",
        "string",
    )?;
    let document = RawDocument::parse(
        br#"{"related":{"user":["/user/0"]},"user":[{"id":"1","name":"undeclared"}]}"#,
    )?;
    let report = reader(&plan, "user.name")?.evaluate(&document);
    assert!(report.values.is_empty());
    assert_eq!(report.diagnostics[0].code, "reference_projection");
    Ok(())
}
