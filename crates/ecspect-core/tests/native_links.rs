use ecspect_core::{
    Error,
    model::definitions::ObjectDef,
    raw_document::RawDocument,
    validation::{SchemaCompiler, SchemaPlan},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
fn fixture() -> Result<(SchemaCompiler, Value), Error> {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/native-validation/links.json"))?;
    let objects: Vec<ObjectDef> = serde_json::from_value(fixture["objects"].clone())?;
    Ok((
        SchemaCompiler::new(
            objects
                .into_iter()
                .map(|o| (o.name.clone(), o))
                .collect::<BTreeMap<_, _>>(),
        )?,
        fixture,
    ))
}
fn check(plan: &SchemaPlan, event: &Value, accepted: bool) -> Result<(), Error> {
    let bytes = serde_json::to_vec(event)?;
    let issues = plan.validate(&RawDocument::parse(&bytes)?);
    assert_eq!(issues.is_empty(), accepted, "{event}: {issues:?}");
    Ok(())
}
#[test]
fn link_tables_preserve_typed_targets_predicates_and_exact_ownership() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    let plan = compiler.compile(serde_json::from_value(f["schema"].clone())?)?;
    check(&plan, &f["event"], true)?;
    check(&plan, &json!({}), true)?;
    for m in f["rejected_event_mutations"]
        .as_array()
        .ok_or_else(|| Error::Invalid("mutations".into()))?
    {
        let path = m["pointer"]
            .as_str()
            .ok_or_else(|| Error::Invalid("pointer".into()))?;
        let mut event = f["event"].clone();
        if path == "/dns/0/question" {
            event["dns"][0]["question"] = m["value"].clone();
        } else {
            *event
                .pointer_mut(path)
                .ok_or_else(|| Error::Invalid(path.into()))? = m["value"].clone();
        }
        check(&plan, &event, false)?;
    }
    Ok(())
}
#[test]
fn link_uniqueness_is_by_pointer_and_grouped_references_preserve_repetitions() -> Result<(), Error>
{
    let (compiler, f) = fixture()?;
    let mut schema = f["schema"].clone();
    schema["record_links"]["ecspect.target.fixture_link"]["to"]["unique"] = json!(true);
    let plan = compiler.compile(serde_json::from_value(schema.clone())?)?;
    let mut event = f["event"].clone();
    let first = event["ecspect"]["target"]["fixture_link"][0].clone();
    event["ecspect"]["target"]["fixture_link"] = json!([first, first]);
    check(&plan, &event, false)?;
    event["ecspect"]["target"]["fixture_link"][1]["to"] = json!("/dns/0/id/1");
    check(&plan, &event, true)?;
    schema["record_links"]["ecspect.target.fixture_link"]["to"]["unique"] = json!(false);
    schema["fields"]["ecspect.target.fixture_link"]["fields"]["to"]["cardinality"] = json!("array");
    let plan = compiler.compile(serde_json::from_value(schema)?)?;
    for refs in [
        json!([]),
        json!(["/dns/0/id/1", "/dns/0/id/0", "/dns/0/id/1"]),
    ] {
        let mut event = f["event"].clone();
        event["ecspect"]["target"]["fixture_link"][0]["to"] = refs;
        check(&plan, &event, true)?;
    }
    Ok(())
}
#[test]
fn link_predicates_require_declared_scalar_leaves_and_compatible_domains() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    for (end, key) in [
        ("to", "invalid_predicates"),
        ("from", "invalid_object_predicates"),
    ] {
        for predicate in f[key]
            .as_array()
            .ok_or_else(|| Error::Invalid(key.into()))?
        {
            let mut schema = f["schema"].clone();
            schema["record_links"]["ecspect.target.fixture_link"][end]["predicates"] =
                predicate.clone();
            assert!(
                compiler.compile(serde_json::from_value(schema)?).is_err(),
                "{predicate}"
            );
        }
    }
    Ok(())
}

#[test]
fn link_alternatives_keep_their_own_predicates_and_reject_overlapping_roots() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    let mut schema = f["schema"].clone();
    schema["fields"]["service"] =
        json!({"cardinality":"scalar","fields":{"id":{"cardinality":"scalar"}}});
    let target = &mut schema["record_links"]["ecspect.target.fixture_link"]["to"];
    target
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("target".into()))?
        .remove("within");
    target["alternatives"] = json!([{"root":"service","descend":[{"field":"id"}],"value_type":"string","predicates":{"lexical":"long_decimal"}}]);
    let plan = compiler.compile(serde_json::from_value(schema.clone())?)?;
    for (identity, accepted) in [("13", true), ("9223372036854775808", false), ("01", false)] {
        let mut event = f["event"].clone();
        event["service"] = json!({"id":identity});
        event["ecspect"]["target"]["fixture_link"][0]["to"] = json!("/service/id");
        check(&plan, &event, accepted)?;
    }
    for root in ["dns", "service"] {
        let mut bad = schema.clone();
        bad["record_links"]["ecspect.target.fixture_link"]["to"]["alternatives"] =
            json!([{"root":root,"value_type":"string"},{"root":root,"value_type":"string"}]);
        assert!(compiler.compile(serde_json::from_value(bad)?).is_err());
    }
    Ok(())
}
#[test]
fn link_object_predicate_must_be_declared_in_every_selected_variant() -> Result<(), Error> {
    let (compiler, f) = fixture()?;
    let mut schema = f["schema"].clone();
    schema["fields"]["dns"]["fields"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fields".into()))?
        .remove("question.type");
    schema["fields"]["dns"]["fields"]["type"] = json!({"cardinality":"scalar"});
    schema["fields"]["dns"]["variant"] = json!({"field":"type","cases":{"query":{"fields":{"question.type":{"cardinality":"scalar"}}},"answer":{"fields":{"question.type":{"cardinality":"scalar"}}}}});
    schema["record_links"]["ecspect.target.fixture_link"]["from"]["variant"] =
        json!({"cases":["query","answer"]});
    schema["record_links"]["ecspect.target.fixture_link"]["to"]["variant"] =
        json!({"cases":["query","answer"]});
    let plan = compiler.compile(serde_json::from_value(schema.clone())?)?;
    let mut event = f["event"].clone();
    event["dns"][0]["type"] = json!("query");
    event["dns"][1]["type"] = json!("answer");
    check(&plan, &event, true)?;
    event["dns"][0]["question"] = json!({"type":"A"});
    check(&plan, &event, false)?;
    schema["fields"]["dns"]["variant"]["cases"]["answer"] = json!({});
    assert!(compiler.compile(serde_json::from_value(schema)?).is_err());
    Ok(())
}
