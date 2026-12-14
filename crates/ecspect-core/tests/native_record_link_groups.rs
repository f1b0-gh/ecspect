//! Grouped lookup uses native predicates and retains exact source document tokens.
use ecspect_core::{
    Error, model::definitions::ObjectDef, raw_document::RawDocument, validation::SchemaCompiler,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const BINDING: &str = "ecspect.target.fixture_link";

fn compiler() -> Result<SchemaCompiler, Error> {
    let object: ObjectDef = serde_json::from_value(json!({
        "name":"fixture_link","instantiated_as":"fixture_link","roles":["target"],
        "fields":[{"path":"ecspect.target.fixture_link.from","type":"keyword"},
            {"path":"ecspect.target.fixture_link.to","type":"keyword"},
            {"path":"ecspect.target.fixture_link.context","type":"keyword"}]
    }))?;
    SchemaCompiler::new(BTreeMap::from([(object.name.clone(), object)]))
}

fn schema() -> Value {
    json!({"format_version":1,"fields":{
        "process":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"},"parent":{"cardinality":"scalar","fields":{"pid":{"cardinality":"scalar"}}}},"variant":{"field":"name","cases":{"source":{},"foreign":{}}}},
        "rule":{"cardinality":"array","fields":{"id":{"cardinality":"scalar"},"category":{"cardinality":"scalar"}},"variant":{"field":"category","cases":{"policy":{},"foreign":{}}}},
        "ecspect.target.fixture_link":{"cardinality":"array","fields":{"from":{"cardinality":"scalar","required":true},"to":{"cardinality":"scalar","required":true},"context":{"cardinality":"scalar","required":true}}}
    },"record_links":{"ecspect.target.fixture_link":{
        "from":{"root":"process","variant":"source"},
        "to":{"root":"process","variant":"source","descend":[{"field":"parent"}],"within":"from"},
        "context":{"root":"rule","variant":"policy"}
    }}})
}

#[test]
fn grouped_rows_preserve_exact_numbers_and_check_within_and_extra_endpoints() -> Result<(), Error> {
    let plan = compiler()?.compile(serde_json::from_value(schema())?)?;
    let bytes=br#"{"process":[{"name":"source","parent":{"pid":9.007199254740993e15}},{"name":"source","parent":{"pid":2}},{"name":"foreign","parent":{"pid":3}}],"rule":[{"category":"policy"},{"category":"foreign"}],"ecspect":{"target":{"fixture_link":[{"from":"/process/0","to":"/process/0/parent","context":"/rule/0"},{"from":"/process/0","to":"/process/0/parent","context":"/rule/0"}]}}}"#;
    let doc = RawDocument::parse(bytes)?;
    let index = plan.record_link_groups(BINDING, "from", "to", &doc)?;
    let rows = index.resolve("/process/0")?;
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0].link_pointer, rows[1].link_pointer);
    assert_eq!(
        rows[0].target.get("pid").and_then(|n| n.number_token()),
        Some("9.007199254740993e15")
    );
    assert!(index.resolve("/process/1")?.is_empty());
    assert!(index.resolve("/process/2").is_err());
    for (key, value) in [
        ("to", json!("/process/1/parent")),
        ("context", json!("/rule/1")),
        ("context", Value::Null),
        ("context", json!(["/rule/0"])),
    ] {
        let mut event: Value = serde_json::from_slice(bytes)?;
        event["ecspect"]["target"]["fixture_link"][1][key] = value;
        let data = serde_json::to_vec(&event)?;
        let doc = RawDocument::parse(&data)?;
        assert!(
            plan.record_link_groups(BINDING, "from", "to", &doc)
                .is_err(),
            "{key}"
        );
    }
    Ok(())
}

#[test]
fn grouped_index_rejects_array_and_primitive_endpoints_and_bounds_candidates() -> Result<(), Error>
{
    let compiler = compiler()?;
    let bytes=br#"{"process":[{"name":"source","parent":{"pid":7}}],"rule":[{"category":"policy","id":"r"}],"ecspect":{"target":{"fixture_link":[]}}}"#;
    let doc = RawDocument::parse(bytes)?;
    for (field, kind) in [("from", "array"), ("to", "array")] {
        let mut spec = schema();
        spec["fields"][BINDING]["fields"][field]["cardinality"] = json!(kind);
        // Isolate endpoint cardinality from the unrelated strict-ancestor rule.
        spec["record_links"][BINDING]["to"] = json!({"root":"rule","variant":"policy"});
        let plan = compiler.compile(serde_json::from_value(spec)?)?;
        assert!(
            plan.record_link_groups(BINDING, "from", "to", &doc)
                .is_err()
        );
    }
    let mut spec = schema();
    spec["record_links"][BINDING]["to"] = json!({"root":"rule.id","value_type":"string"});
    let plan = compiler.compile(serde_json::from_value(spec)?)?;
    assert!(
        plan.record_link_groups(BINDING, "from", "to", &doc)
            .is_err()
    );
    let plan = compiler.compile(serde_json::from_value(schema())?)?;
    for (count, ok) in [(1, true), (4097, false)] {
        let mut event: Value = serde_json::from_slice(bytes)?;
        event["process"] = json!(vec![json!({"name":"source"}); count]);
        let data = serde_json::to_vec(&event)?;
        let doc = RawDocument::parse(&data)?;
        assert_eq!(
            plan.record_link_groups(BINDING, "from", "to", &doc).is_ok(),
            ok
        );
    }
    let mut event: Value = serde_json::from_slice(bytes)?;
    event["process"] = json!(vec![json!({"name":"source"}); 4096]);
    event["rule"] = json!(vec![json!({"category":"policy"}); 4096]);
    let data = serde_json::to_vec(&event)?;
    let doc = RawDocument::parse(&data)?;
    assert!(
        plan.record_link_groups(BINDING, "from", "to", &doc)
            .is_err(),
        "aggregate index budget"
    );
    Ok(())
}
