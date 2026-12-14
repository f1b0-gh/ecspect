//! Native link lookup preserves pointer identity and all endpoint predicates.
use ecspect_core::{
    Error,
    model::definitions::ObjectDef,
    raw_document::RawDocument,
    validation::{SchemaCompiler, SchemaPlan},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn schema() -> Value {
    json!({"format_version":1,"fields":{
        "process":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"},"pid":{"cardinality":"scalar"}},
            "variant":{"field":"name","cases":{"source":{},"foreign":{}}}},
        "rule":{"cardinality":"array","fields":{"id":{"cardinality":"scalar"},"category":{"cardinality":"scalar"}},
            "variant":{"field":"category","cases":{"policy":{},"foreign":{}}}},
        "url":{"cardinality":"array","fields":{"full":{"cardinality":"scalar"},"port":{"cardinality":"scalar"}}},
        "ecspect.target.fixture_link":{"cardinality":"array","fields":{
            "from":{"required":true,"cardinality":"scalar"},"to":{"required":true,"cardinality":"scalar"}}}
    },"record_links":{"ecspect.target.fixture_link":{
        "from":{"root":"process","variant":"source","unique":true},
        "to":{"root":"rule","variant":"policy","alternatives":[{"root":"url","predicates":{"forbidden_fields":["full"]}}]}
    }}})
}
fn compiler() -> Result<SchemaCompiler, Error> {
    let def: ObjectDef = serde_json::from_value(
        json!({"name":"fixture_link","instantiated_as":"fixture_link","roles":["target"],"fields":[
            {"path":"ecspect.target.fixture_link.from","type":"keyword"},
            {"path":"ecspect.target.fixture_link.to","type":"keyword"},
            {"path":"ecspect.target.fixture_link.context","type":"keyword"}
        ]}),
    )?;
    SchemaCompiler::new(BTreeMap::from([(def.name.clone(), def)]))
}
fn document() -> Value {
    json!({"process":[{"name":"source","pid":1},{"name":"source","pid":2},{"name":"foreign"},{"name":"source"}],
        "rule":[{"category":"policy","id":"same"},{"category":"policy","id":"same","exact":9007199254740993u64},{"category":"foreign","id":"same"}],
        "url":[{"port":443},{"full":"https://example.test/"}],
        "ecspect":{"target":{"fixture_link":[{"from":"/process/0","to":"/rule/1"},{"from":"/process/1","to":"/url/0"}]}}})
}
fn plan() -> Result<SchemaPlan, Error> {
    compiler()?.compile(serde_json::from_value(schema())?)
}
#[test]
fn native_link_index_follows_occurrences_and_preserves_exact_values() -> Result<(), Error> {
    let plan = plan()?;
    let encoded =
        serde_json::to_string(&document())?.replace("9007199254740993", "9.007199254740993e15");
    let doc = RawDocument::parse(encoded.as_bytes())?;
    assert!(plan.validate(&doc).is_empty());
    let index = plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)?;
    let linked = index
        .resolve("/process/0")?
        .ok_or_else(|| Error::Invalid("missing association".into()))?;
    assert_eq!(linked.link_pointer, "/ecspect/target/fixture_link/0");
    assert_eq!(linked.target_pointer, "/rule/1");
    assert_eq!(
        linked.target.get("exact").and_then(|v| v.number_token()),
        Some("9.007199254740993e15")
    );
    assert_eq!(
        index.resolve("/process/1")?.map(|r| r.target_pointer),
        Some("/url/0")
    );
    assert!(index.contains_owner("/process/3"));
    assert!(index.resolve("/process/3")?.is_none());
    assert!(!index.contains_owner("/process/2"));
    for bad in ["/process/2", "/process/00", "/process/99", "/rule/1"] {
        assert!(index.resolve(bad).is_err(), "{bad}");
    }
    // Independent records with equal IDs remain different targets.
    let mut v = document();
    v["ecspect"]["target"]["fixture_link"][1]["to"] = json!("/rule/0");
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    let index = plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)?;
    assert_eq!(
        index.resolve("/process/0")?.map(|r| r.target_pointer),
        Some("/rule/1")
    );
    assert_eq!(
        index.resolve("/process/1")?.map(|r| r.target_pointer),
        Some("/rule/0")
    );
    Ok(())
}
#[test]
fn native_link_index_refuses_malformed_ambiguous_and_ineligible_rows() -> Result<(), Error> {
    let plan = plan()?;
    for rows in [
        Value::Null,
        json!({}),
        json!([null]),
        json!([{"from":"/process/0"}]),
        json!([{"from":["/process/0"],"to":"/rule/0"}]),
        json!([{"from":"/process/0","to":["/rule/0"]}]),
        json!([{"from":"/process/2","to":"/rule/0"}]),
        json!([{"from":"/process/0","to":"/rule/2"}]),
        json!([{"from":"/process/0","to":"/url/1"}]),
        json!([{"from":"/process/0","to":"/rule/0/id"}]),
        json!([{"from":"/process/0","to":"/rule/99"}]),
        json!([{"from":"/process/0","to":"/rule/0"},{"from":"/process/0","to":"/rule/0"}]),
    ] {
        let mut v = document();
        v["ecspect"]["target"]["fixture_link"] = rows;
        let bytes = serde_json::to_vec(&v)?;
        let doc = RawDocument::parse(&bytes)?;
        assert!(
            plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)
                .is_err(),
            "{v}"
        );
    }
    for container in [
        json!({}),
        json!({"target":{}}),
        json!({"target":{"fixture_link":[]}}),
    ] {
        let mut v = document();
        v["ecspect"] = container;
        let bytes = serde_json::to_vec(&v)?;
        let doc = RawDocument::parse(&bytes)?;
        assert!(
            plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)?
                .resolve("/process/0")?
                .is_none()
        );
    }
    let mut v = document();
    v["ecspect"]["target"] = Value::Null;
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(
        plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)
            .is_err()
    );
    Ok(())
}
#[test]
fn native_link_index_requires_unique_scalar_record_endpoints_and_bounds_rows() -> Result<(), Error>
{
    let compiler = compiler()?;
    let bytes = serde_json::to_vec(&document())?;
    let doc = RawDocument::parse(&bytes)?;
    let original = compiler.compile(serde_json::from_value(schema())?)?;
    for (binding, from, to) in [
        ("missing", "from", "to"),
        ("ecspect.target.fixture_link", "absent", "to"),
        ("ecspect.target.fixture_link", "to", "from"),
        ("ecspect.target.fixture_link", "from", "from"),
    ] {
        assert!(original.record_link_index(binding, from, to, &doc).is_err());
    }
    let mut s = schema();
    s["record_links"]["ecspect.target.fixture_link"]["from"]["unique"] = json!(false);
    let plan = compiler.compile(serde_json::from_value(s)?)?;
    assert!(
        plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)
            .is_err()
    );
    let mut s = schema();
    s["fields"]["ecspect.target.fixture_link"]["fields"]["to"]["cardinality"] = json!("array");
    let plan = compiler.compile(serde_json::from_value(s)?)?;
    assert!(
        plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)
            .is_err()
    );
    let mut s = schema();
    s["record_links"]["ecspect.target.fixture_link"]["to"] =
        json!({"root":"rule.id","value_type":"string"});
    let plan = compiler.compile(serde_json::from_value(s)?)?;
    assert!(
        plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)
            .is_err()
    );
    let mut v = document();
    v["ecspect"]["target"]["fixture_link"] =
        json!(vec![json!({"from":"/process/0","to":"/rule/0"}); 4097]);
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    let error = original
        .record_link_index("ecspect.target.fixture_link", "from", "to", &doc)
        .err()
        .ok_or_else(|| Error::Invalid("unbounded link index admitted".into()))?;
    assert!(error.to_string().contains("budget"), "{error}");
    let mut v = document();
    v["process"] = json!(vec![json!({"name":"source"}); 4096]);
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(
        original
            .record_link_index("ecspect.target.fixture_link", "from", "to", &doc)?
            .resolve("/process/4095")?
            .is_none()
    );
    v["process"] = json!(vec![json!({"name":"source"}); 4097]);
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(
        original
            .record_link_index("ecspect.target.fixture_link", "from", "to", &doc)
            .is_err()
    );
    v["process"] = json!(vec![json!({"name":"source"}); 4096]);
    v["rule"] = json!(vec![json!({"category":"policy","id":"r"}); 4096]);
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(
        original
            .record_link_index("ecspect.target.fixture_link", "from", "to", &doc)
            .is_err()
    );
    Ok(())
}

#[test]
fn email_policy_and_group_bindings_resolve_through_the_public_selection() -> Result<(), Error> {
    use ecspect_core::{
        catalogue::Catalogue,
        validation::{Selection, ValidationPlan},
    };
    use std::{path::PathBuf, time::Instant};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let begin = Instant::now();
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/messaging/email".into(),
            activity: "send".into(),
            profiles: vec!["profiles/messaging/email_source_context".into()],
        },
    )?;
    eprintln!("preparation_seconds={:.3}", begin.elapsed().as_secs_f64());
    let mut v: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/expected.json"
    ))?;
    v["entity"] =
        json!({"target":[{"id":"p","ecspect":{"context":{"role":"classification_policy"}}}]});
    v["group"] = json!([{"id":"g","ecspect":{"context":{"role":"policy_group"},"group":{"privilege_layout":"reported","privileges":["read"]}}}]);
    v["ecspect"]["target"]["email_classification_policy_link"] = json!([{"classification_ref":"/email/ecspect/classification/0","policy_ref":"/entity/target/0"}]);
    v["ecspect"]["target"]["classification_policy_group_link"] =
        json!([{"policy_ref":"/entity/target/0","group_ref":"/group/0"}]);
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(plan.validate(&doc).structure_valid());
    let policies = plan.record_link_index(
        "ecspect.target.email_classification_policy_link",
        "classification_ref",
        "policy_ref",
        &doc,
    )?;
    let policy = policies
        .resolve("/email/ecspect/classification/0")?
        .ok_or_else(|| Error::Invalid("policy link missing".into()))?;
    assert_eq!(policy.target_pointer, "/entity/target/0");
    let groups = plan.record_link_index(
        "ecspect.target.classification_policy_group_link",
        "policy_ref",
        "group_ref",
        &doc,
    )?;
    let group = groups
        .resolve(policy.target_pointer)?
        .ok_or_else(|| Error::Invalid("group link missing".into()))?;
    assert_eq!(group.target_pointer, "/group/0");
    assert_eq!(group.target.get("id").and_then(|n| n.string()), Some("g"));
    assert!(
        policies
            .resolve("/email/ecspect/classification/1")?
            .is_none()
    );
    v["group"][0]["ecspect"]["context"]["role"] = json!("process_group");
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(
        plan.record_link_index(
            "ecspect.target.classification_policy_group_link",
            "policy_ref",
            "group_ref",
            &doc
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn native_link_index_bounds_intermediate_owners_and_malformed_routes() -> Result<(), Error> {
    let mut v = document();
    v["process"] = json!(vec![Value::Null; 8192]);
    v["ecspect"]["target"]["fixture_link"] = json!([]);
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(
        plan()?
            .record_link_index("ecspect.target.fixture_link", "from", "to", &doc)
            .is_err(),
        "malformed routes must not accumulate ignored diagnostics"
    );
    let mut s = schema();
    s["fields"]["process"]["fields"]["parent"] =
        json!({"cardinality":"scalar","fields":{"pid":{"cardinality":"scalar"}}});
    s["record_links"]["ecspect.target.fixture_link"]["from"]["root"] = json!("process.parent");
    s["record_links"]["ecspect.target.fixture_link"]["from"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture endpoint".into()))?
        .remove("variant");
    let plan = compiler()?.compile(serde_json::from_value(s)?)?;
    // No terminal candidates: the pending traversal itself must remain bounded.
    v["process"] = json!(vec![json!({"name":"source"}); 16384]);
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(
        plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)
            .is_err(),
        "intermediate queue escaped the index budget"
    );
    v["process"] = json!([{"name":"source","parent":{"pid":7}}]);
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(
        plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)?
            .resolve("/process/0/parent")?
            .is_none()
    );
    Ok(())
}

#[test]
fn native_link_index_checks_within_and_every_other_endpoint() -> Result<(), Error> {
    let mut s = schema();
    s["fields"]["process"]["fields"]["parent"] =
        json!({"cardinality":"scalar","fields":{"pid":{"cardinality":"scalar"}}});
    s["fields"]["ecspect.target.fixture_link"]["fields"]["context"] =
        json!({"required":true,"cardinality":"scalar"});
    s["record_links"]["ecspect.target.fixture_link"]["to"] =
        json!({"root":"process","variant":"source","descend":[{"field":"parent"}],"within":"from"});
    s["record_links"]["ecspect.target.fixture_link"]["context"] =
        json!({"root":"rule","variant":"policy"});
    let plan = compiler()?.compile(serde_json::from_value(s)?)?;
    let mut v = document();
    v["process"][0]["parent"] = json!({"pid":100});
    v["process"][1]["parent"] = json!({"pid":101});
    v["ecspect"]["target"]["fixture_link"] =
        json!([{"from":"/process/0","to":"/process/0/parent","context":"/rule/0"}]);
    let bytes = serde_json::to_vec(&v)?;
    let doc = RawDocument::parse(&bytes)?;
    assert_eq!(
        plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)?
            .resolve("/process/0")?
            .map(|r| r.target_pointer),
        Some("/process/0/parent")
    );
    for (field, value) in [
        ("to", json!("/process/1/parent")),
        ("context", json!("/rule/2")),
        ("context", Value::Null),
        ("context", json!(["/rule/0"])),
    ] {
        let mut bad = v.clone();
        bad["ecspect"]["target"]["fixture_link"][0][field] = value;
        let bytes = serde_json::to_vec(&bad)?;
        let doc = RawDocument::parse(&bytes)?;
        assert!(
            plan.record_link_index("ecspect.target.fixture_link", "from", "to", &doc)
                .is_err(),
            "{bad}"
        );
    }
    Ok(())
}
