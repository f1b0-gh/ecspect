#![cfg(feature = "analytics")]
use arrow_schema::{DataType, Field, Schema};
use ecspect_core::{Error, model::fields::FieldSchema, validation::SchemaCompiler};
use ecspect_sdk_core::parquet_native::arrow_schema as physical;
use ecspect_sdk_core::parquet_native::layout;
use layout::Layout;
use physical::{ArrowLimits, ArrowPlan};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::OnceLock};

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
fn layout(value: Value) -> Result<Layout, Error> {
    static COMPILER: OnceLock<Result<SchemaCompiler, Error>> = OnceLock::new();
    let compiler = COMPILER
        .get_or_init(|| SchemaCompiler::new(BTreeMap::new()))
        .as_ref()
        .map_err(|e| invalid(&e.to_string()))?;
    let plan = compiler.compile(serde_json::from_value::<FieldSchema>(value)?)?;
    Layout::compile(&plan.mapping_shape()?)
}
fn field<'a>(schema: &'a Schema, path: &[&str]) -> Result<&'a Field, Error> {
    let (first, rest) = path
        .split_first()
        .ok_or_else(|| invalid("field path required"))?;
    let mut current = schema
        .field_with_name(first)
        .map_err(|e| invalid(&e.to_string()))?;
    for name in rest {
        let DataType::Struct(fields) = current.data_type() else {
            return Err(invalid("expected structural field"));
        };
        current = fields
            .iter()
            .find(|f| f.name() == name)
            .ok_or_else(|| invalid("missing physical child"))?;
    }
    Ok(current)
}
fn logical<'a>(schema: &'a Schema, path: &str) -> Result<&'a Field, Error> {
    let names: Vec<_> = path.split('.').collect();
    let mut physical = Vec::new();
    for (i, name) in names.iter().enumerate() {
        if i > 0 {
            physical.push("value");
        }
        physical.push(*name);
    }
    field(schema, &physical)
}
fn child<'a>(parent: &'a Field, name: &str) -> Result<&'a Field, Error> {
    let DataType::Struct(fields) = parent.data_type() else {
        return Err(invalid("struct required"));
    };
    fields
        .iter()
        .find(|f| f.name() == name)
        .map(|f| f.as_ref())
        .ok_or_else(|| invalid("child missing"))
}

#[test]
fn typed_long_and_repeated_structural_occurrences_have_distinct_branches() -> Result<(), Error> {
    let layout = layout(json!({"format_version":1,"fields":{
        "process.pid":{"cardinality":"scalar"},"process.name":{},
        "dns.answers":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"},"data":{"cardinality":"scalar"}}}
    }}))?;
    let plan = ArrowPlan::compile(&layout)?;
    assert_eq!(
        field(&plan.schema, &["process", "value", "pid", "value", "value"])?.data_type(),
        &DataType::Int64
    );
    let name = logical(&plan.schema, "process.name")?;
    assert_eq!(child(name, "value")?.data_type(), &DataType::Utf8);
    assert!(matches!(
        child(name, "items")?.data_type(),
        DataType::List(_)
    ));
    let answers = logical(&plan.schema, "dns.answers")?;
    assert!(child(answers, "value").is_err());
    let DataType::List(element) = child(answers, "items")?.data_type() else {
        return Err(invalid("answer list required"));
    };
    assert!(!element.is_nullable());
    assert!(matches!(element.data_type(), DataType::Struct(_)));
    assert_eq!(
        logical(&plan.schema, "process.pid")?
            .metadata()
            .get("ecspect.native.path")
            .map(String::as_str),
        Some("process.pid")
    );
    plan.verify(&plan.schema)?;
    assert!(plan.verify(&Schema::empty()).is_err());
    Ok(())
}

#[test]
fn all_native_declared_types_compile_with_exact_numeric_payloads() -> Result<(), Error> {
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
    for (kind, path) in &kinds {
        let cardinality = if kind == "nested" { "array" } else { "scalar" };
        let schema = json!({"format_version":1,"fields":{path:{"cardinality":cardinality}}});
        let tree = layout(schema)?;
        let compiled = ArrowPlan::compile(&tree)?;
        let node = logical(&compiled.schema, path)?;
        assert_eq!(node.metadata().get("ecspect.native.type"), Some(kind));
        let payload = if kind == "nested" {
            let DataType::List(element) = child(node, "items")?.data_type() else {
                return Err(invalid("nested array required"));
            };
            element.as_ref()
        } else {
            child(node, "value")?
        };
        match kind.as_str() {
            "byte" | "short" | "integer" => {
                assert_eq!(child(payload, "value")?.data_type(), &DataType::Int32)
            }
            "long" => assert_eq!(child(payload, "value")?.data_type(), &DataType::Int64),
            "unsigned_long" => assert_eq!(
                child(payload, "value")?.data_type(),
                &DataType::Decimal128(20, 0)
            ),
            "float" | "double" | "half_float" | "scaled_float" => {
                assert_eq!(child(payload, "value")?.data_type(), &DataType::Float64);
                assert!(child(payload, "value")?.is_nullable());
                assert!(!child(payload, "token")?.is_nullable());
            }
            _ => {}
        }
    }
    // Public Layout is not an authority for accepting arbitrary physical kinds.
    let mut forged = layout(json!({"format_version":1,"fields":{"process.pid":{}}}))?;
    let process = forged
        .root
        .children
        .get_mut("process")
        .ok_or_else(|| invalid("process"))?;
    let pid = process
        .children
        .get_mut("pid")
        .and_then(|n| n.field.as_mut())
        .ok_or_else(|| invalid("pid"))?;
    pid.kind = "unknown_future_type";
    assert!(ArrowPlan::compile(&forged).is_err());
    Ok(())
}

#[test]
fn dictionaries_remain_typed_and_only_declared_opaque_values_use_json_text() -> Result<(), Error> {
    let tree = layout(json!({"format_version":1,"fields":{
        "container.labels":{"dictionary_values":"string","cardinality":"scalar"},
        "dll.pe.go_imports.known":{"flattened_value":"string","cardinality":"scalar"},
        "entity.raw.evidence":{"raw_type":"json","cardinality":"scalar"}
    }}))?;
    let plan = ArrowPlan::compile(&tree)?;
    for path in ["container.labels", "dll.pe.go_imports"] {
        let DataType::List(node) = child(logical(&plan.schema, path)?, "value")?.data_type() else {
            return Err(invalid("typed dictionary nodes required"));
        };
        assert_eq!(child(node, "parent")?.data_type(), &DataType::Int32);
        assert_eq!(child(node, "key")?.data_type(), &DataType::Utf8);
        assert_eq!(child(node, "number")?.data_type(), &DataType::Float64);
        assert_eq!(child(node, "token")?.data_type(), &DataType::Utf8);
    }
    assert_eq!(
        child(logical(&plan.schema, "entity.raw.evidence")?, "value")?.data_type(),
        &DataType::Utf8
    );
    let mut altered = plan.schema.clone();
    altered
        .metadata
        .insert("ecspect.native.layout".into(), "other-layout".into());
    assert!(plan.verify(&altered).is_err());
    Ok(())
}

#[test]
fn date_pairs_epoch_policy_geo_and_empty_objects_have_physical_leaves() -> Result<(), Error> {
    let tree = layout(json!({"format_version":1,"fields":{
        "event.created":{"date_pair":true},
        "event.ingested":{"date_encoding":"epoch_millis","cardinality":"scalar"},
        "source.geo.location":{"cardinality":"scalar"},
        "process":{"cardinality":"scalar","fields":{}}
    }}))?;
    let plan = ArrowPlan::compile(&tree)?;
    assert!(child(logical(&plan.schema, "event.created")?, "pair").is_ok());
    let epoch = child(logical(&plan.schema, "event.ingested")?, "value")?;
    assert_eq!(child(epoch, "value")?.data_type(), &DataType::Int64);
    let geo = child(logical(&plan.schema, "source.geo.location")?, "value")?;
    assert_eq!(child(geo, "kind")?.data_type(), &DataType::Int32);
    assert!(matches!(
        child(geo, "coordinates")?.data_type(),
        DataType::List(_)
    ));
    let empty = child(logical(&plan.schema, "process")?, "value")?;
    assert_eq!(child(empty, "empty")?.data_type(), &DataType::Boolean);
    assert!(!child(empty, "empty")?.is_nullable());
    let changed = Schema::new(vec![Field::new("process", DataType::Utf8, true)]);
    assert!(plan.verify(&changed).is_err());
    Ok(())
}

#[test]
fn expanded_physical_fields_depth_and_metadata_are_bounded() -> Result<(), Error> {
    let tree =
        layout(json!({"format_version":1,"fields":{"process.pid":{"cardinality":"scalar"}}}))?;
    let plan = ArrowPlan::compile(&tree)?;
    let exact = ArrowLimits {
        max_fields: plan.fields,
        max_depth: plan.depth,
        max_metadata_bytes: plan.metadata_bytes,
    };
    let same = ArrowPlan::compile_with_limits(&tree, exact)?;
    assert_eq!(same.schema, plan.schema);
    for limits in [
        ArrowLimits {
            max_fields: exact.max_fields - 1,
            ..exact
        },
        ArrowLimits {
            max_depth: exact.max_depth - 1,
            ..exact
        },
        ArrowLimits {
            max_metadata_bytes: exact.max_metadata_bytes - 1,
            ..exact
        },
        ArrowLimits {
            max_fields: 0,
            ..exact
        },
        ArrowLimits {
            max_depth: ArrowLimits::default().max_depth + 1,
            ..exact
        },
    ] {
        assert!(ArrowPlan::compile_with_limits(&tree, limits).is_err());
    }
    Ok(())
}
