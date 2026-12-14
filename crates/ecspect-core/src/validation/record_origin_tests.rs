use super::*;
use serde_json::{Value, json};

fn schema(source_variant: Value, target_variant: Value) -> Value {
    json!({"format_version":1,"fields":{
        "process":{"cardinality":"scalar_or_array","fields":{
            "name":{"cardinality":"scalar"},
            "args":{"cardinality":"array"},
            "parent":{"cardinality":"array","fields":{"pid":{"cardinality":"scalar"},"args":{"cardinality":"array"}}}
        },"variant":{"field":"name","required":false,"cases":{"selected":{},"other":{}},"untagged":{}}}
    },"record_references":{"origin":{
        "source":{"root":"process","variant":source_variant,"descend":[{"field":"args"}]},
        "target":{"root":"process","variant":target_variant,"descend":[{"field":"parent"}]}
    }}})
}
#[test]
fn origin_admission_checks_both_original_owner_branches_without_requiring_new_fields()
-> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for (source_tag, target_tag, input, expected) in [
        (
            json!("selected"),
            json!("selected"),
            json!({"process":{"name":"selected"}}),
            true,
        ),
        (
            json!("selected"),
            json!("other"),
            json!({"process":{"name":"selected"}}),
            false,
        ),
        (
            json!("other"),
            json!("selected"),
            json!({"process":{"name":"selected"}}),
            false,
        ),
        (
            json!({"untagged":true}),
            json!({"untagged":true}),
            json!({"process":{}}),
            true,
        ),
        (
            json!({"untagged":true}),
            json!({"untagged":true}),
            json!({"process":{"name":"selected"}}),
            false,
        ),
    ] {
        let fields = compiler.compile(serde_json::from_value(schema(source_tag, target_tag))?)?;
        fields.check_reference_binding("origin", "process.args", "process.parent", None)?;
        let mut plan = ReferenceInsertionPlan::new();
        plan.extend_record_owner(&fields, "origin", "process")?;
        let bytes = serde_json::to_vec(&input)?;
        let original = RawDocument::parse(&bytes)?;
        assert_eq!(plan.allows(&original, "/process", "/process"), expected);
        assert!(!plan.allows(&original, "/process/other", "/process/other"));
    }
    Ok(())
}
#[test]
fn origin_admission_keeps_array_owners_separate_and_intersects_active_authorities()
-> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let selected = compiler.compile(serde_json::from_value(schema(
        json!("selected"),
        json!("selected"),
    ))?)?;
    let other = compiler.compile(serde_json::from_value(schema(
        json!("other"),
        json!("other"),
    ))?)?;
    let conflict = compiler.compile(serde_json::from_value(schema(
        json!("selected"),
        json!("other"),
    ))?)?;
    let mut plan = ReferenceInsertionPlan::new();
    plan.extend_record_owner(&selected, "origin", "process")?;
    let raw = RawDocument::parse(br#"{"process":[{"name":"selected"},{"name":"other"}]}"#)?;
    assert!(plan.allows(&raw, "/process/0", "/process/0"));
    assert!(!plan.allows(&raw, "/process/1", "/process/1"));
    assert!(!plan.allows(&raw, "/process/0", "/process/1"));
    plan.extend_record_owner(&other, "origin", "process")?;
    assert!(plan.allows(&raw, "/process/1", "/process/1"));
    plan.extend_record_owner(&conflict, "origin", "process")?;
    assert!(!plan.allows(&raw, "/process/0", "/process/0"));
    for text in [
        r#"{"process":null}"#,
        r#"{"process":42}"#,
        r#"{"process":[]}"#,
    ] {
        let raw = RawDocument::parse(text.as_bytes())?;
        assert!(!plan.allows(&raw, "/process", "/process"));
    }
    Ok(())
}
#[test]
fn origin_admission_refuses_descendant_array_owners_and_target_refinements() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let mut declaration = schema(json!("selected"), json!("selected"));
    declaration["record_references"]["origin"]["source"]["descend"] =
        json!([{"field":"parent"},{"field":"args"}]);
    let fields = compiler.compile(serde_json::from_value(declaration)?)?;
    let mut plan = ReferenceInsertionPlan::new();
    assert!(
        plan.extend_record_owner(&fields, "origin", "process")
            .is_err()
    );
    let mut declaration = schema(json!("selected"), json!("selected"));
    declaration["fields"]["process"]["fields"]["parent"]["fields"]["name"] =
        json!({"cardinality":"scalar"});
    declaration["fields"]["process"]["fields"]["parent"]["variant"] =
        json!({"field":"name","cases":{"tag":{}}});
    declaration["record_references"]["origin"]["target"]["descend"][0]["variant"] = json!("tag");
    let fields = compiler.compile(serde_json::from_value(declaration)?)?;
    assert!(
        plan.extend_record_owner(&fields, "origin", "process")
            .is_err()
    );
    Ok(())
}

#[test]
fn constructed_origin_requires_exact_ancestor_and_keeps_new_owners_separate() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let mut declaration = schema(json!("selected"), json!("selected"));
    declaration["fields"]["process"]["fields"]["parent"] = json!({"cardinality":"array","fields":{
        "name":{"cardinality":"scalar"},"args":{"cardinality":"array"},
        "group":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}}},
        "variant":{"field":"name","cases":{"selected":{},"other":{}}}});
    declaration["record_references"]["origin"] = json!({
        "source":{"root":"process","variant":"selected","descend":[{"field":"parent","variant":"selected"},{"field":"args"}]},
        "target":{"root":"process","variant":"selected","descend":[{"field":"parent","variant":"selected"},{"field":"group"}]},
        "within":{"kind":"source_ancestor","depth":1}});
    let fields = compiler.compile(serde_json::from_value(declaration.clone())?)?;
    let mut plan = ReferenceInsertionPlan::new();
    let conditions = plan.extend_constructed_record_owner(&fields, "origin", "process.parent")?;
    assert!(conditions.contains(&"process.name".into()));
    assert!(conditions.contains(&"process.parent.name".into()));
    let raw = RawDocument::parse(
        br#"{"process":{"name":"selected","parent":[{"name":"selected"},{"name":"other"}]}}"#,
    )?;
    assert!(plan.allows(&raw, "/process/parent/0", "/process/parent/0"));
    assert!(!plan.allows(&raw, "/process/parent/1", "/process/parent/1"));
    assert!(!plan.allows(&raw, "/process/parent/0", "/process/parent/1"));
    assert!(!plan.allows(
        &RawDocument::parse(br#"{"process":{"name":"other","parent":[{"name":"selected"}]}}"#)?,
        "/process/parent/0",
        "/process/parent/0"
    ));
    assert!(!plan.allows(
        &RawDocument::parse(br#"{"process":{"name":"selected"}}"#)?,
        "/process/parent/0",
        "/process/parent/0"
    ));
    assert!(
        ReferenceInsertionPlan::new()
            .extend_record_owner(&fields, "origin", "process.parent")
            .is_err()
    );
    for within in [
        None,
        Some(json!({"kind":"source_root"})),
        Some(json!({"kind":"source_ancestor","depth":0})),
    ] {
        let mut bad = declaration.clone();
        if let Some(within) = within {
            bad["record_references"]["origin"]["within"] = within;
        } else if let Some(o) = bad["record_references"]["origin"].as_object_mut() {
            o.remove("within");
        }
        if let Ok(fields) = compiler.compile(serde_json::from_value(bad)?) {
            assert!(
                ReferenceInsertionPlan::new()
                    .extend_constructed_record_owner(&fields, "origin", "process.parent")
                    .is_err()
            );
        }
    }
    assert!(
        ReferenceInsertionPlan::new()
            .extend_constructed_record_owner(&fields, "origin", "process")
            .is_err()
    );
    Ok(())
}
