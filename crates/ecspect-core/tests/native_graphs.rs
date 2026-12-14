use ecspect_core::{
    Error,
    model::definitions::ObjectDef,
    raw_document::RawDocument,
    validation::{SchemaCompiler, SchemaPlan},
};
use serde_json::Value;
use std::collections::BTreeMap;
fn fixture() -> Result<(SchemaCompiler, Value), Error> {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/native-validation/graphs.json"))?;
    let objects: Vec<ObjectDef> = serde_json::from_value(fixture["objects"].clone())?;
    let compiler = SchemaCompiler::new(
        objects
            .into_iter()
            .map(|o| (o.name.clone(), o))
            .collect::<BTreeMap<_, _>>(),
    )?;
    Ok((compiler, fixture))
}
fn check(plan: &SchemaPlan, event: &Value, accepted: bool) -> Result<(), Error> {
    let bytes = serde_json::to_vec(event)?;
    let issues = plan.validate(&RawDocument::parse(&bytes)?);
    assert_eq!(issues.is_empty(), accepted, "{event}: {issues:?}");
    Ok(())
}
#[test]
fn graph_cycles_and_shared_nodes_preserve_owner_and_native_witnesses() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    let plan = compiler.compile(serde_json::from_value(f["schema"].clone())?)?;
    for event in f["accepted"]
        .as_array()
        .ok_or_else(|| Error::Invalid("accepted fixtures".into()))?
    {
        check(&plan, event, true)?;
    }
    for event in f["rejected"]
        .as_array()
        .ok_or_else(|| Error::Invalid("rejected fixtures".into()))?
    {
        check(&plan, event, false)?;
    }
    for mutation in f["rejected_mutations"]
        .as_array()
        .ok_or_else(|| Error::Invalid("mutations".into()))?
    {
        let path = mutation["pointer"]
            .as_str()
            .ok_or_else(|| Error::Invalid("pointer".into()))?;
        let mut event = f["accepted"][0].clone();
        *event
            .pointer_mut(path)
            .ok_or_else(|| Error::Invalid(path.into()))? = mutation["value"].clone();
        check(&plan, &event, false)?;
    }
    Ok(())
}
#[test]
fn graph_implicit_primary_entity_keeps_exact_identity_and_relationship_owner() -> Result<(), Error>
{
    let (compiler, f) = fixture()?;
    let plan = compiler.compile(serde_json::from_value(f["primary"]["schema"].clone())?)?;
    let mut event = f["primary"]["event"].clone();
    check(&plan, &event, true)?;
    event["event"]["ecspect"]["graph"][0]["edges"][0]["native_relation_ref"] =
        serde_json::json!("/entity/target/0/relationships/depends_on/entity/id/0");
    check(&plan, &event, false)
}
#[test]
fn graph_declarations_require_typed_distinct_collections_and_native_owners() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    for mutation in f["invalid_schema_mutations"]
        .as_array()
        .ok_or_else(|| Error::Invalid("mutations".into()))?
    {
        let path = mutation["pointer"]
            .as_str()
            .ok_or_else(|| Error::Invalid("pointer".into()))?;
        let mut schema = f["schema"].clone();
        *schema
            .pointer_mut(path)
            .ok_or_else(|| Error::Invalid(path.into()))? = mutation["value"].clone();
        assert!(
            compiler.compile(serde_json::from_value(schema)?).is_err(),
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn graph_owner_variant_filters_only_the_selected_graph_occurrences() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    let mut schema = f["schema"].clone();
    schema["fields"]["event.ecspect.graph"]["fields"]["label"] =
        serde_json::json!({"cardinality":"scalar"});
    schema["fields"]["event.ecspect.graph"]["variant"] =
        serde_json::json!({"field":"label","cases":{"capture":{},"skip":{}}});
    schema["record_graphs"]["resource"]["owner"] =
        serde_json::json!({"root":"event.ecspect.graph","variant":"capture"});
    let plan = compiler.compile(serde_json::from_value(schema)?)?;
    for (label, accepted) in [("skip", true), ("capture", false)] {
        let mut event = f["accepted"][0].clone();
        event["event"]["ecspect"]["graph"][0]["label"] = serde_json::json!(label);
        event["event"]["ecspect"]["graph"][0]["nodes"][1]["key"] = serde_json::json!("a");
        check(&plan, &event, accepted)?;
    }
    Ok(())
}
