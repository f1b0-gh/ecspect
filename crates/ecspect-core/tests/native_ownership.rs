use ecspect_core::{Error, raw_document::RawDocument, validation::SchemaCompiler};
use serde_json::{Value, json};
use std::collections::BTreeMap;
fn schema(within: Value, target: Value) -> Value {
    json!({"format_version":1,"fields":{
        "dns":{"cardinality":"array","fields":{
            "id":{"cardinality":"scalar","required":true},
            "answers":{"cardinality":"array","fields":{
                "name":{"cardinality":"scalar"},"data":{"cardinality":"scalar"},"type":{"cardinality":"scalar"}
            }}
        }},
        "service":{"cardinality":"array","fields":{"id":{"cardinality":"scalar"},"name":{}}}
    },"record_references":{"selected":{
        "source":{"root":"dns","descend":[{"field":"answers"},{"field":"data"}]},
        "target":target,"within":within
    }}})
}
fn check(
    compiler: &SchemaCompiler,
    schema: &Value,
    event: Value,
    accepted: bool,
) -> Result<(), Error> {
    let plan = compiler.compile(serde_json::from_value(schema.clone())?)?;
    let bytes = serde_json::to_vec(&event)?;
    let issues = plan.validate(&RawDocument::parse(&bytes)?);
    assert_eq!(issues.is_empty(), accepted, "{event}: {issues:?}");
    Ok(())
}
#[test]
fn source_ownership_keeps_root_and_nested_occurrences_distinct() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let target = json!({"root":"dns","descend":[{"field":"answers"},{"field":"type"}],"value_type":"string"});
    for (within, sibling) in [
        (json!({"kind":"source_root"}), true),
        (json!({"kind":"source_ancestor","depth":1}), false),
    ] {
        let schema = schema(within, target.clone());
        for (pointer, accepted) in [
            ("/dns/0/answers/0/type", true),
            ("/dns/0/answers/1/type", sibling),
            ("/dns/1/answers/0/type", false),
            ("/dns/00/answers/0/type", false),
        ] {
            check(
                &compiler,
                &schema,
                json!({"dns":[{"id":"a","answers":[{"data":pointer,"type":"A"},{"type":"AAAA"}]},{"id":"b","answers":[{"type":"A"}]}]}),
                accepted,
            )?;
        }
    }
    Ok(())
}
#[test]
fn referenced_owner_authorizes_only_the_selected_field_or_array_member() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let target = json!({"root":"service","descend":[{"field":"name"}],"value_type":"string"});
    for (within, root_ref) in [
        (json!({"kind":"source_reference","field":"id"}), true),
        (
            json!({"kind":"source_ancestor_reference","field":"name","depth":1,"target_field":"name"}),
            false,
        ),
        (
            json!({"kind":"source_ancestor_reference_fields","field":"name","depth":1,"target_fields":["name","id"]}),
            false,
        ),
    ] {
        let schema = schema(within, target.clone());
        for (owner, reference, accepted) in [
            ("/service/0", "/service/0/name/1", true),
            ("/service/0", "/service/1/name", false),
            ("/service/1", "/service/1/name", true),
            ("/service/00", "/service/0/name/1", false),
            ("/service/0/name", "/service/0/name/1", false),
            ("/service/0", "/service/0/name/01", false),
        ] {
            check(
                &compiler,
                &schema,
                json!({"dns":[{"id":if root_ref {owner}else{"a"},"answers":[{"name":owner,"data":reference}]}],"service":[{"name":["one","two"]},{"name":"three"}]}),
                accepted,
            )?;
        }
        let mut event = json!({"dns":[{"id":"a","answers":[{}]}]});
        check(&compiler, &schema, event.clone(), true)?;
        event["dns"][0]["answers"][0]["data"] = json!("/service/0/name");
        event["service"] = json!([{"name":"one"}]);
        check(&compiler, &schema, event, false)?;
    }
    Ok(())
}
#[test]
fn target_back_reference_matches_exact_selected_source_ancestor() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for (within, owner) in [
        (json!({"kind":"target_reference","field":"id"}), "/dns/0"),
        (
            json!({"kind":"target_ancestor_reference","field":"id","depth":1}),
            "/dns/0/answers/0",
        ),
    ] {
        let schema = schema(within, json!("service"));
        for (back, accepted) in [
            (owner, true),
            ("/dns/1", false),
            ("/dns/0/answers/1", false),
        ] {
            check(
                &compiler,
                &schema,
                json!({"dns":[{"id":"a","answers":[{"data":"/service/0"},{}]},{"id":"b"}],"service":[{"id":back}]}),
                accepted,
            )?;
        }
    }
    Ok(())
}
#[test]
fn ownership_admission_refuses_invalid_depths_routes_and_owner_fields() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for within in [
        json!({"kind":"source_ancestor","depth":0}),
        json!({"kind":"source_ancestor","depth":2}),
        json!({"kind":"source_reference","field":"missing"}),
        json!({"kind":"source_ancestor_reference","field":"name","depth":2,"target_field":"name"}),
        json!({"kind":"source_ancestor_reference_fields","field":"name","depth":1,"target_fields":["name","name"]}),
        json!({"kind":"target_ancestor_reference","field":"id","depth":0}),
    ] {
        assert!(
            compiler
                .compile(serde_json::from_value(schema(within, json!("service")))?)
                .is_err()
        );
    }
    let mut schema = schema(
        json!({"kind":"source_reference","field":"id"}),
        json!({"root":"service","descend":[{"field":"name"}],"value_type":"string"}),
    );
    schema["fields"]["dns"]["fields"]["id"]["required"] = json!(false);
    assert!(
        compiler
            .compile(serde_json::from_value(schema.clone())?)
            .is_err()
    );
    schema["fields"]["dns"]["fields"]["id"]["required"] = json!(true);
    schema["fields"]["dns"]["fields"]["id"]["cardinality"] = json!("array");
    assert!(compiler.compile(serde_json::from_value(schema)?).is_err());
    Ok(())
}

#[test]
fn owner_selection_chooses_exact_occurrence_and_explicit_untagged_fallback() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let within = json!({"kind":"source_ancestor_selection","field":"name","depth":1,"cases":[
        {"selectors":{"type":["pair"]},"target_field":"name","index":1},
        {"selectors":{"type":["single"]},"target_field":"name"},
        {"selectors":{"type":{"absent":true}},"target_field":"name","selection":"untagged_field"}
    ]});
    let mut schema = schema(
        within,
        json!({"root":"service","descend":[{"field":"name"}],"value_type":"string"}),
    );
    schema["fields"]["service"]["fields"]["type"] = json!({"cardinality":"scalar"});
    for (service, target, accepted) in [
        (
            json!({"type":"pair","name":["same","same"]}),
            "/service/0/name/1",
            true,
        ),
        (
            json!({"type":"pair","name":["same","same"]}),
            "/service/0/name/0",
            false,
        ),
        (
            json!({"type":"single","name":"same"}),
            "/service/0/name",
            true,
        ),
        (
            json!({"type":"single","name":["same"]}),
            "/service/0/name/0",
            false,
        ),
        (json!({"name":["same","same"]}), "/service/0/name/0", true),
        (json!({"name":["same","same"]}), "/service/0/name/1", true),
        (
            json!({"type":"other","name":"same"}),
            "/service/0/name",
            false,
        ),
    ] {
        check(
            &compiler,
            &schema,
            json!({"dns":[{"id":"a","answers":[{"name":"/service/0","data":target}]}],"service":[service]}),
            accepted,
        )?;
    }
    for cases in [
        json!([]),
        json!([{"selectors":{"type":["pair"]},"target_field":"name"},{"selectors":{"type":["pair"]},"target_field":"name","index":0}]),
        json!([{"selectors":{"missing":["x"]},"target_field":"name"}]),
        json!([{"selectors":{"type":{"absent":true}},"target_field":"name","selection":"untagged_field"}]),
    ] {
        let mut bad = schema.clone();
        bad["record_references"]["selected"]["within"]["cases"] = cases;
        assert!(compiler.compile(serde_json::from_value(bad)?).is_err());
    }
    Ok(())
}
