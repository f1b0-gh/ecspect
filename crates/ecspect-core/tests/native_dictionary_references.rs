use ecspect_core::{
    Error,
    raw_document::RawDocument,
    validation::{SchemaCompiler, SchemaPlan},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
fn check(plan: &SchemaPlan, value: Value, accepted: bool) -> Result<(), Error> {
    let bytes = serde_json::to_vec(&value)?;
    let issues = plan.validate(&RawDocument::parse(&bytes)?);
    assert_eq!(issues.is_empty(), accepted, "{value}: {issues:?}");
    Ok(())
}
#[test]
fn dictionary_references_select_encoded_keys_or_string_occurrences() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for selection in ["keys", "values"] {
        let schema = json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"},"labels":{"dictionary_values":"string","cardinality":"scalar"}},"record_references":{"label":{"source":"message","target":{"root":"labels","value_type":"string","dictionary":selection}}}});
        let plan = compiler.compile(serde_json::from_value(schema)?)?;
        for (pointer, key, value) in [
            ("/labels/", true, true),
            ("/labels/a~1~0", true, true),
            ("/labels/arr", true, false),
            ("/labels/arr/0", false, true),
            ("/labels/arr/00", false, false),
            ("/labels/empty", true, false),
            ("/labels/a~1~2", false, false),
            ("/labels/arr/-", false, false),
        ] {
            check(
                &plan,
                json!({"message":pointer,"labels":{"":"zero","a/~":"one","arr":["two","three"],"empty":[]}}),
                if selection == "keys" { key } else { value },
            )?;
        }
    }
    Ok(())
}
fn schema(kind: &str) -> Value {
    json!({"format_version":1,"fields":{
        "dns":{"cardinality":"array","fields":{"answers":{"cardinality":"array","fields":{"name":{"cardinality":"scalar","required":true},"data":{"cardinality":"scalar"}}}}},
        "container":{"cardinality":"array","fields":{"labels":{"cardinality":"scalar","dictionary_values":"string"}}}
    },"record_references":{"value":{
        "source":{"root":"dns","descend":[{"field":"answers"},{"field":"data"}]},
        "target":{"root":"container","descend":[{"field":"labels"}],"value_type":"string","dictionary":if kind=="source_entry_reference" {"values"}else{"keys"}},
        "within":if kind=="source_entry_reference" {json!({"kind":kind,"field":"name","depth":1})}else{json!({"kind":kind,"field":"name","depth":1,"target_field":"labels"})}
    }}})
}
#[test]
fn dictionary_keys_preserve_selected_native_container_owner() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiler.compile(serde_json::from_value(schema(
        "source_ancestor_dictionary_reference",
    ))?)?;
    for (target, accepted) in [
        ("/container/0/labels/", true),
        ("/container/0/labels/a~1b", true),
        ("/container/1/labels/", false),
        ("/container/0/labels/a~1b/0", false),
    ] {
        check(
            &plan,
            json!({"dns":[{"answers":[{"name":"/container/0","data":target}]}],"container":[{"labels":{"":"v","a/b":["w"]}},{"labels":{"":"other"}}]}),
            accepted,
        )?;
    }
    Ok(())
}
#[test]
fn dictionary_entry_values_cannot_cross_selected_key_or_owner() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiler.compile(serde_json::from_value(schema("source_entry_reference"))?)?;
    for (entry, target, accepted) in [
        ("/container/0/labels/a", "/container/0/labels/a/0", true),
        ("/container/0/labels/a", "/container/0/labels/a/1", true),
        ("/container/0/labels/a", "/container/0/labels/b", false),
        ("/container/0/labels/a", "/container/1/labels/a", false),
        ("/container/0/labels/b", "/container/0/labels/b", true),
        ("/container/0/labels/a", "/container/0/labels/a/01", false),
    ] {
        check(
            &plan,
            json!({"dns":[{"answers":[{"name":entry,"data":target}]}],"container":[{"labels":{"a":["one","two"],"b":"three"}},{"labels":{"a":"four"}}]}),
            accepted,
        )?;
    }
    Ok(())
}
