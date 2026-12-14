use super::{FieldSelection, SelectedFields};
use crate::{
    Error,
    validation::{MappingCardinality, MappingRepresentation, MappingShape, SchemaCompiler},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::OnceLock};

fn shape(value: Value) -> Result<MappingShape, Error> {
    static COMPILER: OnceLock<Result<SchemaCompiler, Error>> = OnceLock::new();
    let compiler = COMPILER
        .get_or_init(|| SchemaCompiler::new(BTreeMap::new()))
        .as_ref()
        .map_err(|error| Error::Invalid(error.to_string()))?;
    compiler
        .compile(serde_json::from_value(value)?)?
        .mapping_shape()
}
fn selection(fields: &[&str], subtrees: &[&str]) -> FieldSelection {
    FieldSelection {
        fields: fields.iter().map(|s| (*s).into()).collect(),
        subtrees: subtrees.iter().map(|s| (*s).into()).collect(),
    }
}

#[test]
fn leaf_selection_retains_array_parents_without_unselected_siblings() -> Result<(), Error> {
    let shape = shape(json!({"format_version":1,"fields":{
        "dns.answers":{"cardinality":"array","fields":{
            "name":{"cardinality":"scalar"},"type":{"cardinality":"scalar"}}},
        "process.pid":{"cardinality":"scalar"}
    }}))?;
    let selected = SelectedFields::compile(&shape, &selection(&["dns.answers.name"], &[]))?;
    assert_eq!(
        selected.fields().keys().copied().collect::<Vec<_>>(),
        ["dns.answers", "dns.answers.name"]
    );
    assert_eq!(
        selected.fields()["dns.answers"].cardinality(),
        MappingCardinality::Array
    );
    assert!(std::ptr::eq(
        selected.fields()["dns.answers.name"],
        &shape.fields()["dns.answers.name"]
    ));
    assert_eq!(selected.roots(), ["dns.answers.name"]);
    Ok(())
}

#[test]
fn structural_subtrees_expand_on_segment_boundaries_and_preserve_exact_kinds() -> Result<(), Error>
{
    let shape = shape(json!({"format_version":1,"fields":{
        "process.pid":{"cardinality":"scalar"},"process.name":{"cardinality":"scalar"},
        "process.parent.pid":{"cardinality":"scalar"},"event.action":{"cardinality":"scalar"}
    }}))?;
    let selected = SelectedFields::compile(&shape, &selection(&[], &["process"]))?;
    assert_eq!(selected.fields().len(), 3);
    assert_eq!(selected.fields()["process.pid"].kind(), "long");
    assert!(SelectedFields::compile(&shape, &selection(&[], &["pro"])).is_err());
    assert!(SelectedFields::compile(&shape, &selection(&["process"], &[])).is_err());
    Ok(())
}

#[test]
fn selection_cannot_split_dictionary_keys_or_opaque_payloads() -> Result<(), Error> {
    let shape = shape(json!({"format_version":1,"fields":{
        "dll.pe.go_imports":{"cardinality":"scalar"},
        "dll.pe.go_imports.known":{"flattened_value":"string","cardinality":"scalar"},
        "entity.raw.evidence":{"raw_type":"json","cardinality":"scalar"}
    }}))?;
    let selected = SelectedFields::compile(
        &shape,
        &selection(&["dll.pe.go_imports", "entity.raw.evidence"], &[]),
    )?;
    assert_eq!(selected.fields().len(), 2);
    for path in ["dll.pe.go_imports.known", "entity.raw.evidence.message"] {
        assert!(
            SelectedFields::compile(&shape, &selection(&[path], &[])).is_err(),
            "{path}"
        );
    }
    let whole = SelectedFields::compile(&shape, &selection(&[], &["dll"]))?;
    assert_eq!(
        whole.fields().keys().copied().collect::<Vec<_>>(),
        ["dll.pe.go_imports"]
    );
    assert!(SelectedFields::compile(&shape, &selection(&[], &["dll.pe.go_imports"])).is_err());
    Ok(())
}

#[test]
fn a_literal_constraint_alone_cannot_invent_an_atomic_storage_owner() -> Result<(), Error> {
    let shape = shape(json!({"format_version":1,"fields":{
        "dll.pe.go_imports.known":{"flattened_value":"string","cardinality":"scalar"}
    }}))?;
    assert!(SelectedFields::compile(&shape, &selection(&[], &["dll"])).is_err());
    assert!(SelectedFields::compile(&shape, &selection(&["dll.pe.go_imports"], &[])).is_err());
    Ok(())
}

#[test]
fn invalid_empty_overlapping_unknown_and_indexed_selectors_refuse() -> Result<(), Error> {
    let shape = shape(json!({"format_version":1,"fields":{
        "dns.answers":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}},
        "process.pid":{"cardinality":"scalar"}
    }}))?;
    for selected in [
        selection(&[], &[]),
        selection(&[""], &[]),
        selection(&["process..pid"], &[]),
        selection(&["process.pid", "process.pid"], &[]),
        selection(&["process.pid"], &["process"]),
        selection(&["missing"], &[]),
        selection(&[], &["missing"]),
        selection(&["dns.answers.0.name"], &[]),
        selection(&["dns.answers"], &[]),
        selection(&[], &["process.pid"]),
        selection(&[], &["dns", "dns.answers"]),
    ] {
        assert!(
            SelectedFields::compile(&shape, &selected).is_err(),
            "{selected:?}"
        );
    }
    let accepted = SelectedFields::compile(&shape, &selection(&["process.pid"], &["dns.answers"]))?;
    assert_eq!(accepted.fields().len(), 3);
    Ok(())
}

#[test]
fn selector_limits_refuse_before_building_a_projection() -> Result<(), Error> {
    let shape = shape(json!({"format_version":1,"fields":{"process.pid":{}}}))?;
    for selected in [
        FieldSelection {
            fields: vec!["process.pid".into(); 4097],
            subtrees: vec![],
        },
        FieldSelection {
            fields: vec!["x".repeat(4 * 1024 * 1024 + 1)],
            subtrees: vec![],
        },
        FieldSelection {
            fields: vec![vec!["x"; 65].join(".")],
            subtrees: vec![],
        },
    ] {
        assert!(SelectedFields::compile(&shape, &selected).is_err());
    }
    Ok(())
}

#[test]
fn selector_count_boundary_accepts_all_roots_and_preserves_order_independence() -> Result<(), Error>
{
    let fields: serde_json::Map<String, Value> = (0..4096)
        .map(|index| {
            (
                format!("event.ecspect.projection.item_{index}"),
                json!({"cardinality":"scalar"}),
            )
        })
        .collect();
    let owner = serde_json::from_value(json!({
        "name":"projection_fixture", "instantiated_as":"projection", "roles":["target"],
        "fields":fields.keys().map(|path| json!({"path":path,"type":"long"})).collect::<Vec<_>>()
    }))?;
    let compiler = SchemaCompiler::new(BTreeMap::from([("projection_fixture".into(), owner)]))?;
    let shape = compiler
        .compile(serde_json::from_value(
            json!({"format_version":1,"fields":fields}),
        )?)?
        .mapping_shape()?;
    let mut request = FieldSelection {
        fields: shape.fields().keys().cloned().collect(),
        subtrees: vec![],
    };
    let selected = SelectedFields::compile(&shape, &request)?;
    assert_eq!(selected.fields().len(), 4096);
    request.fields.reverse();
    let reordered = SelectedFields::compile(&shape, &request)?;
    assert_eq!(selected.roots(), reordered.roots());
    assert_eq!(
        selected.fields().keys().collect::<Vec<_>>(),
        reordered.fields().keys().collect::<Vec<_>>()
    );
    request
        .fields
        .push("event.ecspect.projection.excess".into());
    assert!(SelectedFields::compile(&shape, &request).is_err());
    Ok(())
}

#[test]
fn selected_fields_keep_variant_cardinality_and_all_admitted_representations() -> Result<(), Error>
{
    let shape = shape(json!({"format_version":1,"fields":{
        "event.action":{"cardinality":"scalar","allowed_values":["a","b"]},
        "event.created":{"date_pair":true},"process.args":{"cardinality":"array","keyword_tuple":["string","string"]}
    },"if_present":{"event.action":{"fields":{"event.created":{"cardinality":"scalar"}}}},
    "variant":{"field":"event.action","cases":{
        "a":{"fields":{"process.name":{"cardinality":"scalar"}}},
        "b":{"fields":{"process.name":{"cardinality":"array"}}}
    }}}))?;
    let selected = SelectedFields::compile(
        &shape,
        &selection(&["event.created", "process.args", "process.name"], &[]),
    )?;
    assert_eq!(
        selected.fields()["process.name"].cardinality(),
        MappingCardinality::ScalarOrArray
    );
    assert_eq!(
        selected.fields()["event.created"].representations(),
        shape.fields()["event.created"].representations()
    );
    assert!(
        selected.fields()["process.args"]
            .representations()
            .contains(&MappingRepresentation::KeywordTuple)
    );
    assert!(!selected.fields().contains_key("event.action"));
    // Selection does not replace the original validator or claim its predicates.
    assert!(shape.fields().contains_key("event.action"));
    Ok(())
}
