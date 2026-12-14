use super::*;
use crate::model::definitions::ObjectDef;
use serde_json::{Value, json};

fn compiler(objects: Value) -> Result<SchemaCompiler, Error> {
    let objects: Vec<ObjectDef> = serde_json::from_value(objects)?;
    SchemaCompiler::new(objects.into_iter().map(|o| (o.name.clone(), o)).collect())
}
fn fixture(name: &str) -> Result<Value, Error> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/native-validation")
        .join(format!("{name}.json"));
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}
fn witness(
    name: &str,
    family: &str,
    compiler: &SchemaCompiler,
    source: Value,
    good: Value,
    bad: Value,
) -> Result<Value, Error> {
    let plan = compiler.compile(serde_json::from_value(source)?)?;
    for (event, expected) in [(&good, true), (&bad, false)] {
        let raw = serde_json::to_vec(event)?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&raw)?).is_empty(),
            expected
        );
    }
    let schema = plan.export_json_schema()?;
    assert_eq!(schema, plan.export_json_schema()?);
    let parsed: Value = serde_json::from_str(&schema)?;
    let relations = &parsed["x-ecspect-native-relations"];
    assert_eq!(relations["format_version"], 1);
    assert_eq!(relations["validation_required"], true);
    assert_eq!(relations["groups"][0]["kind"], family);
    assert_eq!(parsed["x-ecspect-native-checks"][0]["check"], family);
    if let Some(root) = std::env::var_os("ECSPECT_SCHEMA_FIXTURES") {
        std::fs::create_dir_all(&root)?;
        let cases = json!([
            {"input":serde_json::to_string(&good)?,"native":true,"schema":true},
            {"input":serde_json::to_string(&bad)?,"native":false,"schema":true},
            {"input":"[]","native":false,"schema":false}
        ]);
        std::fs::write(
            std::path::PathBuf::from(root).join(format!("relation_{name}.json")),
            format!("{{\"schema\":{schema},\"cases\":{cases}}}\n"),
        )?;
    }
    Ok(relations["groups"][0]["items"][0].clone())
}

#[test]
fn json_text_descriptor_keeps_mode_and_selected_route() -> Result<(), Error> {
    let detail = witness(
        "json_text",
        "json_text",
        &compiler(json!([]))?,
        json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"}},"record_json_text":{"payload":{"source":"message","mode":"object_exact"}}}),
        json!({"message":"{}"}),
        json!({"message":"[]"}),
    )?;
    assert_eq!(detail["name"], "payload");
    assert_eq!(detail["mode"], "object_exact");
    assert_eq!(detail["route"]["steps"][0]["field"], "message");
    assert_eq!(detail["route"]["steps"][0]["shape"], "scalar");
    assert_eq!(detail["route"]["terminal"], json!({"value":"string"}));
    Ok(())
}

#[test]
fn environment_descriptor_keeps_owner_and_aligned_fields() -> Result<(), Error> {
    let c = compiler(
        json!([{"name":"process_environment_metadata","instantiated_as":"environment","roles":["target"],"fields":[{"path":"process.ecspect.environment.native_name_equals_count","type":"long"}]}]),
    )?;
    let event = |count| json!({"process":[{"env_vars":["A=B"],"ecspect":{"environment":{"native_name_equals_count":[count]}}}]});
    let detail = witness(
        "environment",
        "environment",
        &c,
        json!({"format_version":1,"fields":{"process":{"cardinality":"array","fields":{"env_vars":{"cardinality":"array"},"ecspect.environment.native_name_equals_count":{"cardinality":"array"}}}},"record_environment_bindings":{"native":{"owner":"process","values":"env_vars","counts":"ecspect.environment.native_name_equals_count"}}}),
        event(0),
        event(1),
    )?;
    assert_eq!(detail["owner"]["steps"][0]["shape"], "array");
    assert_eq!(detail["values"], "env_vars");
    assert_eq!(
        detail["counts"],
        "ecspect.environment.native_name_equals_count"
    );
    Ok(())
}

#[test]
fn link_descriptor_keeps_endpoints_ownership_and_compiled_lexical_rule() -> Result<(), Error> {
    let f = fixture("links")?;
    let mut bad = f["event"].clone();
    bad["ecspect"]["target"]["fixture_link"][0]["to"] = json!("/dns/99/id/0");
    let detail = witness(
        "links",
        "links",
        &compiler(f["objects"].clone())?,
        f["schema"].clone(),
        f["event"].clone(),
        bad,
    )?;
    assert_eq!(detail["path"], "ecspect.target.fixture_link");
    assert_eq!(detail["endpoints"]["to"]["within"], "from");
    assert_eq!(
        detail["endpoints"]["to"]["routes"][0]["predicate"]["values"],
        json!(["12"])
    );
    let rule = &detail["endpoints"]["to"]["routes"][0]["predicate"]["lexical"]["shared"];
    assert!(rule["pattern"].as_str().is_some_and(|s| !s.is_empty()));
    assert!(rule["lowercase"].is_boolean());
    assert_eq!(
        detail["endpoints"]["from"]["routes"][0]["predicate"]["forbidden"],
        json!(["question.type"])
    );
    Ok(())
}

#[test]
fn numeric_reference_descriptor_keeps_target_predicate() -> Result<(), Error> {
    let event = |v| json!({"message":"/event/risk_score","event":{"risk_score":v}});
    let detail = witness(
        "references",
        "references",
        &compiler(json!([]))?,
        json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"},"event.risk_score":{"cardinality":"scalar"}},"record_references":{"score":{"source":"message","target":{"root":"event.risk_score","value_type":"number","predicates":{"numeric":"exact_float32_integer"}}}}}),
        event(16_777_216),
        event(16_777_217),
    )?;
    assert_eq!(detail["targets"][0]["kind"], "number");
    assert_eq!(detail["targets"][0]["predicate"]["numeric"], true);
    assert_eq!(detail["source"]["steps"][0]["field"], "message");
    Ok(())
}

#[test]
fn reference_descriptor_keeps_inverse_projection_and_ownership() -> Result<(), Error> {
    let f = fixture("mirrors")?;
    let mut bad = f["event"].clone();
    bad["event"]["ecspect"]["manager_fixture"][0]["manager_ref"] = json!("/missing");
    let detail = witness(
        "mirror",
        "references",
        &compiler(f["objects"].clone())?,
        f["schema"].clone(),
        f["event"].clone(),
        bad,
    )?;
    assert_eq!(detail["ownership"]["rule"]["target"]["field"], "parent_ref");
    assert_eq!(detail["mirror"]["source_reference"], "native_ref");
    assert_eq!(
        detail["mirror"]["field"],
        "entity.relationships.supervises.user"
    );
    assert_eq!(
        detail["mirror"]["fields"],
        json!(["id", "name", "domain", "email"])
    );
    Ok(())
}

#[test]
fn graph_descriptor_keeps_native_witness_routes() -> Result<(), Error> {
    let f = fixture("graphs")?;
    let good = f["accepted"][0].clone();
    let mut bad = good.clone();
    bad["event"]["ecspect"]["graph"][0]["edges"][0]["target_ref"] = json!("missing");
    let detail = witness(
        "graphs",
        "graphs",
        &compiler(f["objects"].clone())?,
        f["schema"].clone(),
        good,
        bad,
    )?;
    assert_eq!(detail["name"], "resource");
    assert_eq!(detail["native"]["identity"], "native_uid_ref");
    assert_eq!(
        detail["native"]["owners"][0]["owner"]["steps"][0]["field"],
        "entity.target"
    );
    assert!(detail["native"]["owners"][0]["relations"]["owns"].is_object());
    Ok(())
}

#[test]
fn tree_descriptor_keeps_selection_roots_children_and_mirrors() -> Result<(), Error> {
    let f = fixture("tree-mirrors")?;
    let mut bad = f["event"].clone();
    bad["trace"]["id"] = json!("/missing");
    let detail = witness(
        "trees",
        "trees",
        &compiler(f["objects"].clone())?,
        f["schema"].clone(),
        f["event"].clone(),
        bad,
    )?;
    assert_eq!(detail["name"], "lineage");
    assert_eq!(
        detail["nodes"]["steps"][0]["selection"]["cases"],
        json!(["parent", "subject"])
    );
    assert_eq!(detail["roots"][0]["steps"][0]["field"], "trace.id");
    let children = detail["children"]
        .as_array()
        .ok_or_else(|| invalid("test", "children missing"))?;
    assert_eq!(children.len(), 2);
    assert!(children.iter().any(|c| c["mirror"]["first"] == true
        && c["mirror"]["unless"] == "ecspect.tree_fixture.parent_ref"));
    assert!(
        children
            .iter()
            .all(|c| c["mirror"]["fields"] == json!(["pid", "name", "entity_id"]))
    );
    Ok(())
}
