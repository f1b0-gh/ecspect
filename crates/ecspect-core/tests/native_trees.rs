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
    let schema = json!({"format_version":1,"fields":{
        "trace.id":{"cardinality":"array"},
        "event.ecspect.manager_fixture":{"cardinality":"array","fields":{"native_ref":{"cardinality":"scalar"},"manager_ref":{"cardinality":"array"}},"variant":{"field":"native_ref","cases":{"node":{},"other":{}}}}
    },"record_trees":{"example":{"nodes":{"root":"event.ecspect.manager_fixture","variant":"node"},"roots":["trace.id"],"children":"manager_ref"}}});
    Ok((
        SchemaCompiler::new(objects.into_iter().map(|o| (o.name.clone(), o)).collect())?,
        schema,
    ))
}
fn check(plan: &SchemaPlan, event: Value, accepted: bool) -> Result<(), Error> {
    let bytes = serde_json::to_vec(&event)?;
    let issues = plan.validate(&RawDocument::parse(&bytes)?);
    assert_eq!(issues.is_empty(), accepted, "{event}: {issues:?}");
    Ok(())
}
fn record(roots: Value, nodes: Value) -> Value {
    json!({"trace":{"id":roots},"event":{"ecspect":{"manager_fixture":nodes}}})
}
#[test]
fn occurrence_forest_requires_reachability_unique_ownership_and_acyclic_edges() -> Result<(), Error>
{
    let (compiler, schema) = fixture()?;
    let plan = compiler.compile(serde_json::from_value(schema)?)?;
    let p = "/event/ecspect/manager_fixture";
    let nodes = json!([{"native_ref":"node","manager_ref":[format!("{p}/1")]},{"native_ref":"node","manager_ref":[]},{"native_ref":"other"}]);
    check(
        &plan,
        record(json!([format!("{p}/0")]), nodes.clone()),
        true,
    )?;
    check(&plan, json!({}), true)?;
    for roots in [
        json!([]),
        json!([format!("{p}/1")]),
        json!([format!("{p}/0"), format!("{p}/1")]),
        json!([format!("{p}/00")]),
        json!([format!("{p}/2")]),
    ] {
        check(&plan, record(roots, nodes.clone()), false)?;
    }
    for children in [
        json!([format!("{p}/1"), format!("{p}/1")]),
        json!([format!("{p}/0")]),
        json!([format!("{p}/2")]),
        json!([format!("{p}/01")]),
    ] {
        let mut bad = nodes.clone();
        bad[0]["manager_ref"] = children;
        check(&plan, record(json!([format!("{p}/0")]), bad), false)?;
    }
    let mut cycle = nodes;
    cycle[1]["manager_ref"] = json!([format!("{p}/0")]);
    check(&plan, record(json!([format!("{p}/0")]), cycle), false)?;
    Ok(())
}
#[test]
fn typed_forest_children_select_the_declared_target_variant() -> Result<(), Error> {
    let (compiler, mut schema) = fixture()?;
    schema["fields"]["event.ecspect.manager_fixture"]["variant"]["cases"]["leaf"] =
        json!({"forbidden":["manager_ref"]});
    schema["record_trees"]["example"]["nodes"]["variant"] = json!({"cases":["node","leaf"]});
    schema["record_trees"]["example"]["children"] = json!({"manager_ref":{"variant":"leaf"}});
    let plan = compiler.compile(serde_json::from_value(schema)?)?;
    let p = "/event/ecspect/manager_fixture";
    for (tag, accepted) in [("leaf", true), ("node", false), ("other", false)] {
        check(
            &plan,
            record(
                json!([format!("{p}/0")]),
                json!([{"native_ref":"node","manager_ref":[format!("{p}/1")]},{"native_ref":tag}]),
            ),
            accepted,
        )?;
    }
    Ok(())
}

#[test]
fn nested_node_pools_keep_child_edges_within_each_owner_occurrence() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(Default::default())?;
    let schema = json!({"format_version":1,"fields":{"dns":{"cardinality":"array","fields":{
        "id":{"cardinality":"scalar"},"answers":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"},"data":{"cardinality":"array"}},"variant":{"field":"type","cases":{"node":{},"other":{}}}}
    }}},"record_trees":{"answers":{"nodes":{"root":"dns","descend":[{"field":"answers"}],"variant":"node"},"roots":[{"source":{"root":"dns","descend":[{"field":"id"}]}}],"children":"data"}}});
    let plan = compiler.compile(serde_json::from_value(schema)?)?;
    let event = json!({"dns":[{"id":"/dns/0/answers/0","answers":[{"type":"node","data":["/dns/0/answers/1"]},{"type":"node"}]},{"id":"/dns/1/answers/0","answers":[{"type":"node","data":["/dns/1/answers/1"]},{"type":"node"}]}]});
    check(&plan, event.clone(), true)?;
    let mut cross = event.clone();
    cross["dns"][0]["answers"][0]["data"] = json!(["/dns/1/answers/1"]);
    check(&plan, cross, false)?;
    // Root ownership is constrained by inline relations when declared; a forest
    // itself only requires roots to be distinct, resolved and collectively complete.
    let mut swapped = event;
    swapped["dns"][0]["id"] = json!("/dns/1/answers/0");
    swapped["dns"][1]["id"] = json!("/dns/0/answers/0");
    check(&plan, swapped, true)?;
    Ok(())
}

#[test]
fn recursive_and_leaf_forests_compose_only_through_selected_owner_nodes() -> Result<(), Error> {
    let (compiler, mut schema) = fixture()?;
    schema["fields"]["event.ecspect.manager_fixture"]["fields"]["projection_ref"] =
        json!({"cardinality":"scalar"});
    schema["fields"]["dns.answers"] = json!({"cardinality":"array","fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"node":{},"other":{}}}});
    schema["record_trees"]["details"] = json!({"nodes":{"root":"dns.answers","variant":"node"},"roots":[{"source":{"root":"event.ecspect.manager_fixture","variant":"node","descend":[{"field":"projection_ref"}]}}],"children":{}});
    let plan = compiler.compile(serde_json::from_value(schema.clone())?)?;
    let p = "/event/ecspect/manager_fixture";
    let mut event = record(
        json!([format!("{p}/0")]),
        json!([{"native_ref":"node","manager_ref":[format!("{p}/1")],"projection_ref":"/dns/answers/0"},{"native_ref":"node","projection_ref":"/dns/answers/1"}]),
    );
    event["dns"] = json!({"answers":[{"type":"node"},{"type":"node"}]});
    check(&plan, event.clone(), true)?;
    let mut duplicate = event;
    duplicate["event"]["ecspect"]["manager_fixture"][1]["projection_ref"] = json!("/dns/answers/0");
    check(&plan, duplicate, false)?;
    schema["record_trees"]["details"]["roots"][0]["source"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("route".into()))?
        .remove("variant");
    assert!(
        compiler
            .compile(serde_json::from_value(schema.clone())?)
            .is_err()
    );
    schema["record_trees"]["details"]["roots"][0]["source"]["variant"] = json!("node");
    schema["fields"]["dns.answers"]["fields"]["data"] = json!({"cardinality":"scalar"});
    schema["record_trees"]["example"]["roots"] =
        json!([{"source":{"root":"dns.answers","variant":"node","descend":[{"field":"data"}]}}]);
    assert!(
        compiler.compile(serde_json::from_value(schema)?).is_err(),
        "cyclic forest declarations accepted"
    );
    Ok(())
}
