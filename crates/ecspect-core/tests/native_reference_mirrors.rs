use ecspect_core::{
    Error,
    model::definitions::ObjectDef,
    raw_document::RawDocument,
    validation::{SchemaCompiler, SchemaPlan},
};
use serde_json::{Value, json};
fn fixture() -> Result<(SchemaCompiler, Value), Error> {
    let f: Value = serde_json::from_str(include_str!("fixtures/native-validation/mirrors.json"))?;
    let objects: Vec<ObjectDef> = serde_json::from_value(f["objects"].clone())?;
    Ok((
        SchemaCompiler::new(objects.into_iter().map(|o| (o.name.clone(), o)).collect())?,
        f,
    ))
}
fn check(plan: &SchemaPlan, event: Value, accepted: bool) -> Result<(), Error> {
    let bytes = serde_json::to_vec(&event)?;
    let issues = plan.validate(&RawDocument::parse(&bytes)?);
    assert_eq!(issues.is_empty(), accepted, "{event}: {issues:?}");
    Ok(())
}
#[test]
fn native_mirrors_keep_order_duplicates_and_absent_versus_empty() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    let plan = compiler.compile(serde_json::from_value(f["schema"].clone())?)?;
    check(&plan, f["event"].clone(), true)?;
    for (path, value) in [
        (
            "/user/entity/relationships/supervises/user/id",
            json!(["alice", "alice", "alias"]),
        ),
        (
            "/user/entity/relationships/supervises/user/name",
            json!("Alice"),
        ),
        (
            "/event/ecspect/manager_fixture/0/native_ref",
            json!("/user/target/1"),
        ),
        (
            "/event/ecspect/manager_fixture/0/native_ref",
            json!("/user/target/00"),
        ),
        (
            "/event/ecspect/manager_fixture/1/native_ref",
            json!("/user/target/0"),
        ),
    ] {
        let mut event = f["event"].clone();
        *event
            .pointer_mut(path)
            .ok_or_else(|| Error::Invalid(path.into()))? = value;
        check(&plan, event, false)?;
    }
    let mut event = f["event"].clone();
    event["user"]["entity"]["relationships"]["supervises"]["user"]["domain"] = json!([]);
    check(&plan, event, false)?;
    let mut event = f["event"].clone();
    event["event"]["ecspect"]["manager_fixture"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("row".into()))?
        .remove("manager_ref");
    check(&plan, event, true)?;
    Ok(())
}
#[test]
fn native_mirror_projection_is_exactly_selected_within_target_owner() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    let mut schema = f["schema"].clone();
    schema["fields"]["user.entity.relationships.supervises.user"]["cardinality"] =
        json!("scalar_or_array");
    schema["record_references"]["manager"]["mirror"]["projection_reference"] =
        json!("projection_ref");
    let plan = compiler.compile(serde_json::from_value(schema)?)?;
    let mut event = f["event"].clone();
    let first = event["user"]["entity"]["relationships"]["supervises"]["user"].clone();
    event["user"]["entity"]["relationships"]["supervises"]["user"] =
        json!([first,{"id":["other"]}]);
    for (pointer, accepted) in [
        ("/user/entity/relationships/supervises/user/0", true),
        ("/user/entity/relationships/supervises/user/1", false),
        ("/user/entity/relationships/supervises/user/00", false),
        ("/user/entity/relationships/supervises/user", false),
    ] {
        event["event"]["ecspect"]["manager_fixture"][1]["projection_ref"] = json!(pointer);
        check(&plan, event.clone(), accepted)?;
    }
    Ok(())
}
