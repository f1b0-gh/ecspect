use ecspect_core::{
    Error,
    model::definitions::ObjectDef,
    raw_document::RawDocument,
    validation::{SchemaCompiler, SchemaPlan},
};
use serde_json::{Value, json};
fn fixture() -> Result<(SchemaCompiler, Value), Error> {
    let f: Value =
        serde_json::from_str(include_str!("fixtures/native-validation/tree-mirrors.json"))?;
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
fn lineage_mirror_preserves_first_ancestor_and_explicit_parent_override() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    let plan = compiler.compile(serde_json::from_value(f["schema"].clone())?)?;
    check(&plan, f["event"].clone(), true)?;
    let mut wrong = f["event"].clone();
    wrong["process"][0]["parent"]["pid"] = json!(41);
    check(&plan, wrong, false)?;
    let mut event = f["event"].clone();
    let mut older = event["process"][1].clone();
    older["pid"] = json!(99);
    event["process"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("process".into()))?
        .push(older);
    event["process"][0]["ecspect"]["tree_fixture"]["ancestors"] = json!(["/process/2"]);
    check(&plan, event.clone(), true)?;
    event["process"][0]["ecspect"]["tree_fixture"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("metadata".into()))?
        .remove("parent_ref");
    event["process"][0]["ecspect"]["tree_fixture"]["ancestors"] =
        json!(["/process/1", "/process/2"]);
    check(&plan, event.clone(), true)?;
    event["process"][0]["ecspect"]["tree_fixture"]["ancestors"] =
        json!(["/process/2", "/process/1"]);
    check(&plan, event, false)?;
    Ok(())
}
#[test]
fn structured_tree_mirrors_compare_complete_ordered_objects_and_absence() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    let mut schema = f["schema"].clone();
    let user = json!({"cardinality":"scalar_or_array","fields":{"id":{},"name":{}}});
    schema["fields"]["process"]["fields"]["user"] = user.clone();
    schema["fields"]["process"]["fields"]["parent"]["fields"]["user"] = user;
    schema["record_trees"]["lineage"]["children"]["ecspect.tree_fixture.parent_ref"]["mirror"]["fields"] =
        json!(["user"]);
    schema["record_trees"]["lineage"]["children"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("children".into()))?
        .remove("ecspect.tree_fixture.ancestors");
    let plan = compiler.compile(serde_json::from_value(schema)?)?;
    let mut event = f["event"].clone();
    event["process"][1]["user"] = json!([{"id":["a","a"],"name":"Alice"},{"id":"b"}]);
    event["process"][0]["parent"]["user"] = event["process"][1]["user"].clone();
    check(&plan, event.clone(), true)?;
    event["process"][0]["parent"]["user"][0]["id"] = json!(["a"]);
    check(&plan, event, false)?;
    Ok(())
}

#[test]
fn inverse_tree_mirror_normalizes_native_keyword_arrays_on_target() -> Result<(), Error> {
    let (compiler, _) = fixture()?;
    let schema = json!({"format_version":1,"fields":{"trace.id":{"cardinality":"scalar"},"user":{"cardinality":"array","fields":{
        "id":{},"name":{},"email":{},"domain":{},
        "entity.relationships.supervises.user":{"cardinality":"scalar","fields":{"id":{},"name":{},"email":{},"domain":{}}},
        "ecspect.tree_fixture.context":{"cardinality":"scalar"},"ecspect.tree_fixture.manager_ref":{"cardinality":"scalar"}
    },"variant":{"field":"ecspect.tree_fixture.context","cases":{"subject":{},"manager":{}}}}},"record_trees":{"directory":{
        "nodes":{"root":"user","variant":{"cases":["subject","manager"]}},"roots":["trace.id"],"children":{
            "ecspect.tree_fixture.manager_ref":{"variant":"manager","mirror":{"field":"entity.relationships.supervises.user","fields":["id","name","email","domain"],"on_target":true,"array_values":true}}
        }
    }}});
    let plan = compiler.compile(serde_json::from_value(schema.clone())?)?;
    let event = json!({"trace":{"id":"/user/0"},"user":[
        {"id":["a","alias","a"],"name":"Alice","email":[],"ecspect":{"tree_fixture":{"context":"subject","manager_ref":"/user/1"}}},
        {"id":"manager","entity":{"relationships":{"supervises":{"user":{"id":["a","alias","a"],"name":["Alice"],"email":[]}}}},"ecspect":{"tree_fixture":{"context":"manager"}}}
    ]});
    check(&plan, event.clone(), true)?;
    let mut wrong = event;
    wrong["user"][1]["entity"]["relationships"]["supervises"]["user"]["domain"] = json!([]);
    check(&plan, wrong, false)?;
    for (key, value) in [
        ("first", json!(true)),
        ("on_target", json!(false)),
        ("unless", json!("ecspect.tree_fixture.manager_ref")),
    ] {
        let mut bad = schema.clone();
        bad["record_trees"]["directory"]["children"]["ecspect.tree_fixture.manager_ref"]["mirror"]
            [key] = value;
        assert!(compiler.compile(serde_json::from_value(bad)?).is_err());
    }
    Ok(())
}

#[test]
fn numeric_tree_mirrors_do_not_merge_distinct_original_decimal_values() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    let plan = compiler.compile(serde_json::from_value(f["schema"].clone())?)?;
    let mut event = f["event"].clone();
    event["process"][0]["parent"]["pid"] = json!("__LEFT__");
    event["process"][1]["pid"] = json!("__RIGHT__");
    let template = serde_json::to_string(&event)?;
    for (left, right, accepted) in [
        ("9007199254740992.0", "9007199254740992.0", true),
        ("9007199254740992.0", "9007199254740993.0", false),
        ("42", "42.0", false),
        ("42.0", "42.00", true),
    ] {
        let raw = template
            .replace("\"__LEFT__\"", left)
            .replace("\"__RIGHT__\"", right);
        let issues = plan.validate(&RawDocument::parse(raw.as_bytes())?);
        assert_eq!(issues.is_empty(), accepted, "{left} vs {right}: {issues:?}");
    }
    Ok(())
}
