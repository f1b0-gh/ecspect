#![cfg(feature = "analytics")]
use arrow_values::{Limits, Value};
use ecspect_core::{
    Error,
    model::fields::FieldSchema,
    raw_document::RawDocument,
    validation::{SchemaCompiler, SchemaPlan},
};
use ecspect_sdk_core::parquet_native::arrow_schema;
use ecspect_sdk_core::parquet_native::arrow_values;
use ecspect_sdk_core::parquet_native::layout;
use ecspect_sdk_core::parquet_native::physical_rows;
use ecspect_sdk_core::parquet_native::rows;
use layout::Layout;
use physical_rows::PhysicalRows;
use rows::{Cell, RowLimits, Rows};
use serde_json::json;
use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
};
fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
fn plan(value: serde_json::Value) -> Result<SchemaPlan, Error> {
    static COMPILER: OnceLock<Result<SchemaCompiler, Error>> = OnceLock::new();
    COMPILER
        .get_or_init(|| SchemaCompiler::new(BTreeMap::new()))
        .as_ref()
        .map_err(|e| invalid(&e.to_string()))?
        .compile(serde_json::from_value::<FieldSchema>(value)?)
}
fn roundtrip(spec: serde_json::Value, documents: &[&str]) -> Result<(), Error> {
    let plan = plan(spec)?;
    let layout = Layout::compile(&plan.mapping_shape()?)?;
    let rows = Rows::new(&layout, RowLimits::default())?;
    let codec = PhysicalRows::new(&layout, RowLimits::default())?;
    let mut cells = Vec::new();
    for text in documents {
        let document = RawDocument::parse(text.as_bytes())?;
        assert!(
            plan.validate(&document).is_empty(),
            "{:?}",
            plan.validate(&document)
        );
        cells.push(rows.encode(&document)?);
    }
    let batch = codec.encode(&cells, Limits::default())?;
    assert_eq!(
        batch.schema().as_ref(),
        &arrow_schema::ArrowPlan::compile(&layout)?.schema
    );
    let restored = codec.decode(&batch, Limits::default())?;
    assert_eq!(restored.len(), documents.len());
    for (cell, text) in restored.iter().zip(documents) {
        let actual = rows.decode(cell)?;
        assert_eq!(
            actual,
            RawDocument::parse(text.as_bytes())?.write_compact()?
        );
        assert!(
            plan.validate(&RawDocument::parse(actual.as_bytes())?)
                .is_empty()
        );
    }
    let empty = codec.encode(&[], Limits::default())?;
    assert!(codec.decode(&empty, Limits::default())?.is_empty());
    Ok(())
}
#[test]
fn exact_numbers_occurrences_absence_and_opaque_boundaries_roundtrip() -> Result<(), Error> {
    roundtrip(
        json!({"format_version":1,"fields":{
            "dns.answers":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"},"data":{"cardinality":"scalar"}}},
            "process.pid":{"cardinality":"scalar"},"process.name":{"cardinality":"scalar"},
            "gen_ai.request.frequency_penalty":{"cardinality":"scalar"},
            "entity.raw.evidence":{"raw_type":"json","cardinality":"scalar"}
        }}),
        &[
            "{}",
            r#"{"process":{}}"#,
            r#"{"dns":{"answers":[]},"entity":{"raw":{"evidence":null}}}"#,
            r#"{"dns":{"answers":[{"name":"one","data":"same"},{"name":"two","data":"same"}]},"process":{"pid":9223372036854775807},"gen_ai":{"request":{"frequency_penalty":1e400}}}"#,
            r#"{"process":{"pid":9.007199254740993e15},"entity":{"raw":{"evidence":{"n":1e400,"empty":[],"nil":null}}},"gen_ai":{"request":{"frequency_penalty":-0.0}}}"#,
        ],
    )
}
#[test]
fn dictionaries_dates_geo_and_keyword_tuples_keep_representation() -> Result<(), Error> {
    roundtrip(
        json!({"format_version":1,"fields":{
            "event.created":{"date_pair":true},"event.ingested":{"date_encoding":"epoch_millis","cardinality":"scalar"},
            "process.args":{"cardinality":"array","keyword_tuple":["string","string"]},
            "client.geo.location":{"cardinality":"scalar"},"source.geo.location":{"cardinality":"array"},
            "container.labels":{"cardinality":"scalar","dictionary_values":"string"},
            "dll.pe.go_imports":{"cardinality":"array"}
        }}),
        &[
            r#"{"event":{"created":[1767225600000,"2026-01-01T00:00:00Z"],"ingested":1.7672256e12},"process":{"args":["curl","curl"]},"client":{"geo":{"location":[2.35,48.85]}},"source":{"geo":{"location":[{"lat":48.85,"lon":2.35},{"type":"Point","coordinates":[3,4,1e400]},"u4pruydqqvj"]}},"container":{"labels":{"literal.key":["x","x"]}},"dll":{"pe":{"go_imports":[{}, {"literal.key":[1e400,null,{"x":false}]}]}}}"#,
            r#"{"event":{"created":"2026-01-01T00:00:00Z"},"client":{"geo":{"location":{"type":"Point","coordinates":[3,4]}}},"container":{"labels":{}}}"#,
        ],
    )
}
#[test]
fn scalar_and_array_variants_share_physical_schema() -> Result<(), Error> {
    roundtrip(
        json!({"format_version":1,"fields":{
            "event.action":{"cardinality":"scalar","allowed_values":["a","b"]},
            "cloud.entity.attributes.managed":{"cardinality":"scalar"},"client.ip":{"cardinality":"scalar"}
        },"variant":{"field":"event.action","cases":{
            "a":{"fields":{"process.name":{"cardinality":"scalar"}}},
            "b":{"fields":{"process.name":{"cardinality":"array"}}}
        }}}),
        &[
            r#"{"event":{"action":"a"},"process":{"name":"curl"},"cloud":{"entity":{"attributes":{"managed":false}}},"client":{"ip":"2001:db8::1"}}"#,
            r#"{"event":{"action":"b"},"process":{"name":["curl","curl"]}}"#,
        ],
    )
}
#[test]
fn corrupted_presence_payload_and_numeric_token_are_refused() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{"process.pid":{"cardinality":"scalar"}}}))?;
    let layout = Layout::compile(&plan.mapping_shape()?)?;
    let codec = PhysicalRows::new(&layout, RowLimits::default())?;
    let rows = Rows::new(&layout, RowLimits::default())?;
    let cell = rows.encode(&RawDocument::parse(br#"{"process":{"pid":42}}"#)?)?;
    let batch = codec.encode(&[cell], Limits::default())?;
    let expected = arrow_schema::ArrowPlan::compile(&layout)?;
    let original = arrow_values::decode(&batch, &expected.schema, Limits::default())?;
    for corruption in 0..4 {
        let mut values = original.clone();
        let Value::Struct(process) = &mut values[0][0] else {
            return Err(invalid("process wrapper"));
        };
        if corruption == 0 {
            process[0] = Value::I32(99);
        } else if corruption == 1 {
            process[0] = Value::I32(0);
        } else {
            let Value::Struct(children) = &mut process[1] else {
                return Err(invalid("process children"));
            };
            let Value::Struct(pid) = &mut children[0] else {
                return Err(invalid("pid wrapper"));
            };
            if corruption == 2 {
                pid[1] = Value::Null;
            } else {
                let Value::Struct(number) = &mut pid[1] else {
                    return Err(invalid("numeric payload"));
                };
                number[1] = Value::Text("43");
            }
        }
        let bad = arrow_values::encode(
            Arc::new(expected.schema.clone()),
            &values,
            Limits::default(),
        )?;
        assert!(
            codec.decode(&bad, Limits::default()).is_err(),
            "corruption {corruption}"
        );
    }
    Ok(())
}
#[test]
fn bounds_apply_to_whole_batches_and_each_logical_row() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{"process.pid":{"cardinality":"scalar"}}}))?;
    let layout = Layout::compile(&plan.mapping_shape()?)?;
    let rows = Rows::new(&layout, RowLimits::default())?;
    let cell = rows.encode(&RawDocument::parse(br#"{"process":{"pid":42}}"#)?)?;
    let codec = PhysicalRows::new(&layout, RowLimits::default())?;
    let cells = vec![cell.clone(), cell];
    let batch = codec.encode(&cells, Limits::default())?;
    for limits in [
        Limits {
            max_rows: 1,
            ..Limits::default()
        },
        Limits {
            max_values: 1,
            ..Limits::default()
        },
        Limits {
            max_bytes: 1,
            ..Limits::default()
        },
    ] {
        assert!(codec.encode(&cells, limits).is_err());
        assert!(codec.decode(&batch, limits).is_err());
    }
    let limited = PhysicalRows::new(
        &layout,
        RowLimits {
            max_bytes: 1,
            ..RowLimits::default()
        },
    )?;
    assert!(limited.encode(&cells, Limits::default()).is_err());
    assert!(limited.decode(&batch, Limits::default()).is_err());
    assert!(
        codec
            .encode(&[Cell::Struct(vec![])], Limits::default())
            .is_err()
    );
    Ok(())
}

#[test]
fn every_declared_ecs_kind_has_a_physical_roundtrip() -> Result<(), Error> {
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
    for (kind, path) in kinds {
        let mut fields = serde_json::Map::new();
        fields.insert(path.clone(), json!({}));
        let spec = json!({"format_version":1,"fields":fields});
        let plan = plan(spec.clone())?;
        let layout = Layout::compile(&plan.mapping_shape()?)?;
        let native = layout
            .node(&path)
            .and_then(|n| n.field.as_ref())
            .ok_or_else(|| invalid("missing native field"))?;
        let literal = match kind.as_str() {
            "keyword" | "constant_keyword" | "wildcard" | "text" | "match_only_text"
            | "version" => r#""logs""#,
            "byte" => "127",
            "short" => "32767",
            "integer" => "2147483647",
            "long" => "9223372036854775807",
            "unsigned_long" => "18446744073709551615",
            "double" | "float" | "half_float" | "scaled_float" => "1e400",
            "date" => "1.7672256e12",
            "boolean" => "false",
            "ip" => r#""2001:db8::1""#,
            "object" | "nested" => "{}",
            "flattened" => r#"{"literal.key":[1e400,null,{"a":false}]}"#,
            "geo_point" => "[2.35,48.85]",
            _ => return Err(invalid("uncovered declared native kind")),
        };
        let mut document =
            if native.cardinality == ecspect_core::validation::MappingCardinality::Array {
                format!("[{literal},{literal}]")
            } else {
                literal.to_owned()
            };
        for segment in path.rsplit('.') {
            document = format!("{{{}:{document}}}", serde_json::to_string(segment)?);
        }
        roundtrip(spec, &[&document]).map_err(|e| invalid(&format!("{kind} at {path}: {e}")))?;
    }
    Ok(())
}

fn wrapper_mut<'v, 'text>(
    fields: &::arrow_schema::Fields,
    values: &'v mut [Value<'text>],
    path: &str,
) -> Result<&'v mut Vec<Value<'text>>, Error> {
    let (name, rest) = path
        .split_once('.')
        .map_or((path, None), |(a, b)| (a, Some(b)));
    let index = fields
        .iter()
        .position(|f| f.name() == name)
        .ok_or_else(|| invalid("test field absent"))?;
    let ::arrow_schema::DataType::Struct(wrapper_fields) = fields[index].data_type() else {
        return Err(invalid("test wrapper schema"));
    };
    let Value::Struct(wrapper) = &mut values[index] else {
        return Err(invalid("test wrapper value"));
    };
    let Some(rest) = rest else {
        return Ok(wrapper);
    };
    let payload = wrapper_fields
        .iter()
        .position(|f| f.name() == "value")
        .ok_or_else(|| invalid("test payload absent"))?;
    let ::arrow_schema::DataType::Struct(children) = wrapper_fields[payload].data_type() else {
        return Err(invalid("test children schema"));
    };
    let Value::Struct(values) = &mut wrapper[payload] else {
        return Err(invalid("test children value"));
    };
    wrapper_mut(children, values, rest)
}

#[test]
fn date_geo_and_dictionary_corruption_cannot_be_silently_discarded() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{
        "event.created":{"cardinality":"scalar"},"client.geo.location":{"cardinality":"scalar"},
        "dll.pe.go_imports":{"cardinality":"scalar"}
    }}))?;
    let layout = Layout::compile(&plan.mapping_shape()?)?;
    let codec = PhysicalRows::new(&layout, RowLimits::default())?;
    let rows = Rows::new(&layout, RowLimits::default())?;
    let cell=rows.encode(&RawDocument::parse(br#"{"event":{"created":"2026-01-01T00:00:00Z"},"client":{"geo":{"location":[2,3]}},"dll":{"pe":{"go_imports":{"a":true}}}}"#)?)?;
    let batch = codec.encode(&[cell], Limits::default())?;
    let schema = batch.schema();
    for path in ["event.created", "client.geo.location", "dll.pe.go_imports"] {
        let mut values = arrow_values::decode(&batch, &schema, Limits::default())?;
        let wrapper = wrapper_mut(schema.fields(), &mut values[0], path)?;
        if path == "dll.pe.go_imports" {
            let Value::List(nodes) = &mut wrapper[1] else {
                return Err(invalid("dictionary nodes"));
            };
            let Value::Struct(node) = &mut nodes[1] else {
                return Err(invalid("dictionary node"));
            };
            node[0] = Value::I32(999);
        } else {
            let Value::Struct(payload) = &mut wrapper[1] else {
                return Err(invalid("tagged payload"));
            };
            payload[0] = Value::I32(99);
        }
        let corrupt = arrow_values::encode(schema.clone(), &values, Limits::default())?;
        assert!(codec.decode(&corrupt, Limits::default()).is_err(), "{path}");
    }
    Ok(())
}
