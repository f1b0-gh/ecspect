use ecspect_core::{
    Error,
    elastic::{NativeMapping, Plan},
    model::fields::FieldSchema,
    validation::SchemaCompiler,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn reverse_objects(value: &Value) -> Value {
    match value {
        Value::Object(object) => Value::Object(
            object
                .iter()
                .rev()
                .map(|(key, value)| (key.clone(), reverse_objects(value)))
                .collect(),
        ),
        Value::Array(array) => Value::Array(array.iter().map(reverse_objects).collect()),
        value => value.clone(),
    }
}

#[test]
fn evaluated_definition_key_order_does_not_change_elastic_identity() -> Result<(), Error> {
    let definition = json!({
        "id":"canonical-elastic-proof", "ecs_version":"9.5.0",
        "custom_namespaces":[],
        "fields":[
            {"path":"@timestamp", "kind":"date", "scope":"ecs", "required":true, "many":false},
            {"path":"ecs.version", "kind":"keyword", "scope":"ecs", "required":true, "many":false},
            {"path":"process.pid", "kind":"long", "scope":"ecs",
                   "required":true, "many":false}],
        "correspondences":{"status":"candidate", "source":{"version":"1.9.0", "count":9007199254740993u64}}
    });
    let reversed = reverse_objects(&definition);
    assert_eq!(definition, reversed);
    let first = Plan::from_definition(definition)?;
    let second = Plan::from_definition(reversed)?;
    assert_eq!(
        first.mapping()["mappings"]["_meta"]["definition_sha256"],
        second.mapping()["mappings"]["_meta"]["definition_sha256"],
        "equivalent evaluated definitions must retain one publication identity"
    );
    assert_eq!(
        first.mapping()["mappings"]["_meta"]["correspondences"]["source"]["count"],
        json!(9007199254740993u64)
    );
    Ok(())
}

#[test]
fn native_index_body_retains_default_lexical_wire_order_in_consumer_context() -> Result<(), Error> {
    let schema: FieldSchema = serde_json::from_value(json!({
        "format_version":1,
        "fields":{"process.pid":{"cardinality":"scalar"},"source.ip":{"cardinality":"scalar"}}
    }))?;
    let plan = SchemaCompiler::new(BTreeMap::new())?.compile(schema)?;
    let mapping = NativeMapping::from_schema(&plan)?;
    let mut lexical = mapping.index_body().clone();
    lexical.sort_all_objects();
    assert_eq!(
        serde_json::to_vec(mapping.index_body())?,
        serde_json::to_vec(&lexical)?,
        "generated index request bytes must not depend on serde_json preserve_order"
    );
    Ok(())
}
