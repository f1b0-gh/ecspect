use ecspect_core::{
    Error, elastic::NativeMapping, model::fields::FieldSchema, raw_document::RawDocument,
    validation::SchemaCompiler,
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::OnceLock};
fn compiler() -> Result<&'static SchemaCompiler, Error> {
    static COMPILER: OnceLock<Result<SchemaCompiler, Error>> = OnceLock::new();
    COMPILER
        .get_or_init(|| SchemaCompiler::new(BTreeMap::new()))
        .as_ref()
        .map_err(|e| Error::Invalid(e.to_string()))
}
fn compile(value: Value) -> Result<ecspect_core::validation::SchemaPlan, Error> {
    let schema: FieldSchema = serde_json::from_value(value)?;
    compiler()?.compile(schema)
}
fn field<'a>(body: &'a Value, path: &str) -> &'a Value {
    let mut value = &body["mappings"];
    for part in path.split('.') {
        value = &value["properties"][part];
    }
    value
}
#[test]
fn native_mapping_keeps_all_fifteen_ecs_types_and_multifields() -> Result<(), Error> {
    let fields = BTreeMap::from([
        ("@timestamp", "date"),
        ("agent.build.original", "keyword"),
        ("client.as.number", "long"),
        ("client.geo.location", "geo_point"),
        ("client.ip", "ip"),
        ("cloud.entity.attributes.managed", "boolean"),
        ("cloud.entity.behavior", "object"),
        ("container.cpu.usage", "scaled_float"),
        ("data_stream.dataset", "constant_keyword"),
        ("dll.pe.go_imports", "flattened"),
        ("dll.pe.sections", "nested"),
        ("email.message_id", "wildcard"),
        ("error.message", "match_only_text"),
        ("event.risk_score", "float"),
        ("gen_ai.request.frequency_penalty", "double"),
        ("process.name", "keyword"),
    ]);
    let rules = fields
        .keys()
        .map(|p| (p.to_string(), json!({})))
        .collect::<serde_json::Map<_, _>>();
    let plan = compile(json!({"format_version":1,"fields":rules}))?;
    let shape = plan.mapping_shape()?;
    for (path, kind) in &fields {
        assert_eq!(shape.fields()[*path].kind(), *kind);
    }
    let mapping = NativeMapping::from_schema(&plan)?;
    let body = mapping.index_body();
    for (path, kind) in fields {
        assert_eq!(field(body, path)["type"], kind, "{path}");
    }
    assert_eq!(field(body, "container.cpu.usage")["scaling_factor"], 1000);
    assert_eq!(
        field(body, "process.name")["fields"]["text"]["type"],
        "match_only_text"
    );
    assert_eq!(body["settings"]["index.mapping.source.mode"], "stored");
    assert_eq!(body["mappings"]["dynamic"], false);
    assert_eq!(
        body["mappings"]["_meta"]["native_field_mapping"],
        "compiled-schema-shape"
    );
    assert_eq!(NativeMapping::from_schema(&plan)?.index_body(), body);
    Ok(())
}
#[test]
fn mapping_preserves_nested_owners_literal_dictionaries_and_opaque_payloads() -> Result<(), Error> {
    let plan = compile(json!({"format_version":1,"fields":{
        "dns.answers":{"fields":{"name":{"cardinality":"scalar"},"data":{"cardinality":"scalar"}}},
        "dll.pe.sections":{"fields":{"name":{"cardinality":"scalar"}}},
        "container.labels":{"cardinality":"scalar","dictionary_values":"string"},
        "dll.pe.go_imports":{"fields":{"known":{"flattened_value":"string","cardinality":"scalar"}}},
        "entity.raw.evidence":{"raw_type":"json","cardinality":"scalar"}
    }}))?;
    let mapping = NativeMapping::from_schema(&plan)?;
    let body = mapping.index_body();
    assert_eq!(field(body, "dns.answers")["type"], "object");
    assert_eq!(field(body, "dns.answers.name")["type"], "keyword");
    assert_eq!(field(body, "dll.pe.sections")["type"], "nested");
    assert_eq!(field(body, "dll.pe.sections.name")["type"], "keyword");
    assert_eq!(field(body, "container.labels")["subobjects"], false);
    assert_eq!(field(body, "container.labels")["dynamic"], true);
    assert_eq!(
        body["mappings"]["dynamic_templates"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );
    assert_eq!(field(body, "dll.pe.go_imports")["type"], "flattened");
    assert!(field(body, "dll.pe.go_imports").get("properties").is_none());
    assert_eq!(
        field(body, "entity.raw.evidence"),
        &json!({"type":"object","enabled":false})
    );
    let raw=br#"{"container":{"labels":{"a.b":["x","x"]}},"entity":{"raw":{"evidence":{"a.b":9007199254740993}}}}"#;
    assert!(plan.validate(&RawDocument::parse(raw)?).is_empty());
    Ok(())
}
#[test]
fn variants_union_shapes_but_do_not_replace_validation() -> Result<(), Error> {
    let plan = compile(
        json!({"format_version":1,"fields":{"event.action":{"required":true,"cardinality":"scalar","allowed_values":["a","b"]}},"variant":{"field":"event.action","cases":{
            "a":{"fields":{"process.pid":{"required":true,"cardinality":"scalar"}}},
            "b":{"fields":{"process.name":{"required":true,"cardinality":"scalar"}}}
        }}}),
    )?;
    let mapping = NativeMapping::from_schema(&plan)?;
    assert_eq!(field(mapping.index_body(), "process.pid")["type"], "long");
    assert_eq!(
        field(mapping.index_body(), "process.name")["type"],
        "keyword"
    );
    assert!(
        plan.validate(&RawDocument::parse(
            br#"{"event":{"action":"a"},"process":{"pid":42}}"#
        )?)
        .is_empty()
    );
    assert!(
        !plan
            .validate(&RawDocument::parse(
                br#"{"event":{"action":"a"},"process":{"name":"curl"}}"#
            )?)
            .is_empty()
    );
    Ok(())
}
#[test]
fn conflicting_source_variants_refuse_a_single_mapping() -> Result<(), Error> {
    let plan = compile(
        json!({"format_version":1,"fields":{"event.action":{"cardinality":"scalar","allowed_values":["a","b"]}},"variant":{"field":"event.action","cases":{
            "a":{"fields":{"entity.target.raw.sample":{"raw_type":"long","cardinality":"scalar"}}},
            "b":{"fields":{"entity.target.raw.sample":{"raw_type":"json","cardinality":"scalar"}}}
        }}}),
    )?;
    assert!(plan.mapping_shape().is_err());
    assert!(NativeMapping::from_schema(&plan).is_err());
    Ok(())
}

#[test]
fn conditional_and_untagged_branches_keep_cardinality_and_representations() -> Result<(), Error> {
    use ecspect_core::validation::{MappingCardinality, MappingRepresentation};
    let plan = compile(json!({"format_version":1,"fields":{
        "event.action":{"cardinality":"scalar","allowed_values":["a","b"]},
        "event.created":{"date_pair":true},
        "event.ingested":{"cardinality":"scalar","date_encoding":"epoch_millis"},
        "process.args":{"cardinality":"array","keyword_tuple":["string","string"]}
    },"if_present":{"event.action":{"fields":{"event.created":{"cardinality":"scalar"}}}},
    "variant":{"field":"event.action","required":false,"cases":{
        "a":{"fields":{"process.name":{"cardinality":"scalar"}}},
        "b":{"fields":{"process.name":{"cardinality":"array"}}}
    },"untagged":{"fields":{"process.pid":{"cardinality":"scalar"}}}}}))?;
    let shape = plan.mapping_shape()?;
    assert_eq!(
        shape.fields()["process.name"].cardinality(),
        MappingCardinality::ScalarOrArray
    );
    assert_eq!(
        shape.fields()["process.args"].cardinality(),
        MappingCardinality::Array
    );
    assert!(
        shape.fields()["event.created"]
            .representations()
            .contains(&MappingRepresentation::DatePair)
    );
    assert!(
        shape.fields()["event.created"]
            .representations()
            .contains(&MappingRepresentation::Native)
    );
    assert!(
        shape.fields()["event.ingested"]
            .representations()
            .contains(&MappingRepresentation::EpochMillis)
    );
    assert!(
        shape.fields()["process.args"]
            .representations()
            .contains(&MappingRepresentation::KeywordTuple)
    );
    let mapping = NativeMapping::from_schema(&plan)?;
    assert_eq!(field(mapping.index_body(), "process.pid")["type"], "long");
    assert_eq!(
        field(mapping.index_body(), "event.created")["format"],
        "strict_date_optional_time||epoch_millis"
    );
    Ok(())
}

#[test]
fn a_literal_entry_can_supply_its_flattened_owner_without_a_fake_subfield() -> Result<(), Error> {
    let plan = compile(json!({"format_version":1,"fields":{
        "dll.pe.go_imports.known":{"flattened_value":"string","cardinality":"scalar"}
    }}))?;
    let shape = plan.mapping_shape()?;
    assert!(shape.fields()["dll.pe.go_imports.known"].has_literal_parent());
    let mapping = NativeMapping::from_schema(&plan)?;
    assert_eq!(
        field(mapping.index_body(), "dll.pe.go_imports"),
        &json!({"type":"flattened"})
    );
    Ok(())
}

#[test]
fn admitted_additive_fields_keep_native_types_and_unknown_definitions_still_fail()
-> Result<(), Error> {
    let object = serde_json::from_value(json!({
        "name":"process_environment_metadata","instantiated_as":"environment","roles":["target"],
        "fields":[{"path":"process.ecspect.environment.native_name_equals_count","type":"long"}]
    }))?;
    let compiler = SchemaCompiler::new(BTreeMap::from([(
        "process_environment_metadata".into(),
        object,
    )]))?;
    let plan = compiler.compile(serde_json::from_value(
        json!({"format_version":1,"fields":{
            "process.ecspect.environment.native_name_equals_count":{"cardinality":"scalar"}
        }}),
    )?)?;
    let mapping = NativeMapping::from_schema(&plan)?;
    assert_eq!(
        field(
            mapping.index_body(),
            "process.ecspect.environment.native_name_equals_count"
        ),
        &json!({"type":"long","coerce":false})
    );
    assert!(compile(json!({"format_version":1,"fields":{"source.unknown":{}}})).is_err());
    Ok(())
}
