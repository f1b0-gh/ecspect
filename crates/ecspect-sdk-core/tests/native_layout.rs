#![cfg(feature = "analytics")]
use ecspect_core::{
    Error,
    model::fields::FieldSchema,
    raw_document::{KeyBoundary, RawDocument},
    validation::{MappingCardinality, MappingRepresentation, SchemaCompiler, SchemaPlan},
};
use ecspect_sdk_core::parquet_native::layout;
use layout::{Layout, LayoutLimits};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::OnceLock};

fn compiler() -> Result<&'static SchemaCompiler, Error> {
    static C: OnceLock<Result<SchemaCompiler, Error>> = OnceLock::new();
    C.get_or_init(|| SchemaCompiler::new(BTreeMap::new()))
        .as_ref()
        .map_err(|e| Error::Invalid(e.to_string()))
}
fn plan(value: Value) -> Result<SchemaPlan, Error> {
    compiler()?.compile(serde_json::from_value::<FieldSchema>(value)?)
}
fn field<'a>(layout: &'a Layout, path: &str) -> Result<&'a layout::FieldShape, Error> {
    layout
        .node(path)
        .and_then(|n| n.field.as_ref())
        .ok_or_else(|| Error::Invalid(format!("missing declared storage field {path}")))
}

#[test]
fn object_occurrences_and_branch_cardinality_remain_distinct() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{
        "event.action":{"cardinality":"scalar","allowed_values":["a","b"]},
        "dns.answers":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"},"data":{"cardinality":"scalar"}}},
        "dll.pe.sections":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}}
    },"variant":{"field":"event.action","cases":{
        "a":{"fields":{"process.name":{"cardinality":"scalar"}}},
        "b":{"fields":{"process.name":{"cardinality":"array"}}}
    }}}))?;
    let shape = plan.mapping_shape()?;
    let layout = Layout::compile(&shape)?;
    assert_eq!(layout, Layout::compile(&shape)?);
    assert!(layout.node("dns").is_some_and(|n| n.field.is_none()));
    assert_eq!(
        field(&layout, "dns.answers")?.cardinality,
        MappingCardinality::Array
    );
    assert_eq!(
        field(&layout, "dns.answers")?.boundary,
        KeyBoundary::Structural
    );
    assert_eq!(
        field(&layout, "dns.answers.name")?.cardinality,
        MappingCardinality::Scalar
    );
    assert_eq!(field(&layout, "dll.pe.sections")?.kind, "nested");
    assert_eq!(
        field(&layout, "process.name")?.cardinality,
        MappingCardinality::ScalarOrArray
    );
    for raw in [br#"{"event":{"action":"a"},"process":{"name":"one"},"dns":{"answers":[{"name":"first","data":"x"},{"name":"second","data":"x"}]}}"#.as_slice(),
                br#"{"event":{"action":"b"},"process":{"name":["one","one"]},"dns":{"answers":[]}}"#.as_slice()] {
        assert!(plan.validate(&RawDocument::parse(raw)?).is_empty());
    }
    assert!(
        !plan
            .validate(&RawDocument::parse(
                br#"{"event":{"action":"a"},"process":{"name":["one"]}}"#
            )?)
            .is_empty()
    );
    Ok(())
}

#[test]
fn literal_constraints_keep_the_complete_dictionary_owner_atomic() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{
        "container.labels":{"cardinality":"scalar","dictionary_values":"string"},
        "dll.pe.go_imports.known":{"flattened_value":"string","cardinality":"scalar"},
        "entity.raw.evidence":{"raw_type":"json","cardinality":"scalar"}
    }}))?;
    let shape = plan.mapping_shape()?;
    let layout = Layout::compile(&shape)?;
    assert_eq!(
        field(&layout, "container.labels")?.boundary,
        KeyBoundary::Dictionary
    );
    assert_eq!(field(&layout, "dll.pe.go_imports")?.kind, "flattened");
    assert_eq!(
        field(&layout, "dll.pe.go_imports")?.boundary,
        KeyBoundary::Dictionary
    );
    assert!(layout.node("dll.pe.go_imports.known").is_none());
    assert_eq!(
        field(&layout, "entity.raw.evidence")?.boundary,
        KeyBoundary::Opaque
    );
    assert!(
        layout
            .node("entity.raw.evidence")
            .is_some_and(|n| n.children.is_empty())
    );
    let raw=br#"{"container":{"labels":{"literal.key":["a","a"]}},"dll":{"pe":{"go_imports":{"known":"x","other.key":"y"}}},"entity":{"raw":{"evidence":{"nested.key":{"n":1e400}}}}}"#;
    assert!(plan.validate(&RawDocument::parse(raw)?).is_empty());
    assert!(
        !plan
            .validate(&RawDocument::parse(
                br#"{"dll":{"pe":{"go_imports":{"known":42}}}}"#
            )?)
            .is_empty()
    );
    Ok(())
}

#[test]
fn all_admitted_native_types_and_special_representations_survive() -> Result<(), Error> {
    let reference = ecspect_core::ecs::EcsReference::load()?;
    let mut kinds = BTreeMap::new();
    for (path, native) in reference.paths() {
        if !native.is_multifield() && !native.is_implicit_container() {
            kinds
                .entry(native.kind().to_owned())
                .or_insert(path.to_owned());
        }
    }
    assert_eq!(kinds.len(), 15);
    let mut rules = serde_json::Map::new();
    for path in kinds.values() {
        rules.insert(path.clone(), json!({}));
    }
    rules.insert(
        "entity.raw.evidence".into(),
        json!({"raw_type":"json","cardinality":"scalar"}),
    );
    rules.insert("event.created".into(), json!({"date_pair":true}));
    rules.insert(
        "event.ingested".into(),
        json!({"date_encoding":"epoch_millis","cardinality":"scalar"}),
    );
    rules.insert(
        "process.args".into(),
        json!({"cardinality":"array","keyword_tuple":["string","string"]}),
    );
    let plan = plan(json!({"format_version":1,"fields":rules}))?;
    let shape = plan.mapping_shape()?;
    let layout = Layout::compile(&shape)?;
    for (kind, path) in &kinds {
        assert_eq!(field(&layout, path)?.kind, kind);
    }
    assert_eq!(field(&layout, "entity.raw.evidence")?.kind, "json");
    for (name, representation) in [
        ("event.created", MappingRepresentation::DatePair),
        ("event.ingested", MappingRepresentation::EpochMillis),
        ("process.args", MappingRepresentation::KeywordTuple),
    ] {
        assert!(
            field(&layout, name)?
                .representations
                .contains(&representation)
        );
    }
    Ok(())
}

#[test]
fn implicit_nodes_and_paths_are_bounded_before_returning_a_layout() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{"process.pid":{"cardinality":"scalar"}}}))?;
    let shape = plan.mapping_shape()?;
    let limits = LayoutLimits {
        max_nodes: 3,
        max_depth: 2,
        max_path_bytes: 18,
    };
    let layout = Layout::compile_with_limits(&shape, limits)?;
    assert_eq!((layout.nodes, layout.path_bytes), (3, 18));
    for invalid in [
        LayoutLimits {
            max_nodes: 2,
            ..limits
        },
        LayoutLimits {
            max_depth: 1,
            ..limits
        },
        LayoutLimits {
            max_path_bytes: 17,
            ..limits
        },
        LayoutLimits {
            max_nodes: 0,
            ..limits
        },
        LayoutLimits {
            max_depth: 65,
            ..limits
        },
    ] {
        assert!(Layout::compile_with_limits(&shape, invalid).is_err());
    }
    Ok(())
}

#[test]
fn owned_layout_keeps_union_metadata_after_the_source_plan_is_dropped() -> Result<(), Error> {
    let selected = plan(json!({"format_version":1,"fields":{
        "event.action":{"cardinality":"scalar"},"event.created":{"date_pair":true}
    },"if_present":{"event.action":{"fields":{"event.created":{"cardinality":"scalar"}}}}}))?;
    let layout = {
        let shape = selected.mapping_shape()?;
        Layout::compile(&shape)?
    };
    drop(selected);
    let created = field(&layout, "event.created")?;
    assert!(
        created
            .representations
            .contains(&MappingRepresentation::DatePair)
    );
    assert!(
        created
            .representations
            .contains(&MappingRepresentation::Native)
    );
    assert_eq!(
        layout.node("event.created").map(|n| n.path.as_str()),
        Some("event.created")
    );
    assert!(layout.node("event.created.unknown").is_none());
    // Incompatible native branch types must refuse before a storage layout exists.
    let invalid = plan(
        json!({"format_version":1,"fields":{"event.action":{"cardinality":"scalar","allowed_values":["a","b"]}},"variant":{"field":"event.action","cases":{
            "a":{"fields":{"entity.target.raw.sample":{"raw_type":"long","cardinality":"scalar"}}},
            "b":{"fields":{"entity.target.raw.sample":{"raw_type":"json","cardinality":"scalar"}}}
        }}}),
    )?;
    assert!(invalid.mapping_shape().is_err());
    Ok(())
}
