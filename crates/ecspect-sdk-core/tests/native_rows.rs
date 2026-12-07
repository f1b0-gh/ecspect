#![cfg(feature = "analytics")]
use ecspect_core::{
    Error,
    model::fields::FieldSchema,
    raw_document::RawDocument,
    validation::{SchemaCompiler, SchemaPlan},
};
use ecspect_sdk_core::parquet_native::layout;
use ecspect_sdk_core::parquet_native::rows;
use layout::Layout;
use rows::{Cell, Dynamic, RowLimits, Rows};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::OnceLock};

fn plan(value: Value) -> Result<SchemaPlan, Error> {
    static C: OnceLock<Result<SchemaCompiler, Error>> = OnceLock::new();
    C.get_or_init(|| SchemaCompiler::new(BTreeMap::new()))
        .as_ref()
        .map_err(|e| Error::Invalid(e.to_string()))?
        .compile(serde_json::from_value::<FieldSchema>(value)?)
}
fn roundtrip(plan: &SchemaPlan, raw: &[u8]) -> Result<(Layout, Cell), Error> {
    let doc = RawDocument::parse(raw)?;
    assert!(
        plan.validate(&doc).is_empty(),
        "fixture not admitted: {:?}",
        plan.validate(&doc)
    );
    let layout = Layout::compile(&plan.mapping_shape()?)?;
    let codec = Rows::new(&layout, RowLimits::default())?;
    let cell = codec.encode(&doc)?;
    let decoded = codec.decode(&cell)?;
    assert_eq!(decoded, doc.write_compact()?);
    assert!(
        plan.validate(&RawDocument::parse(decoded.as_bytes())?)
            .is_empty()
    );
    Ok((layout, cell))
}
fn at_mut<'a>(layout: &Layout, cell: &'a mut Cell, path: &str) -> Result<&'a mut Cell, Error> {
    let mut node = &layout.root;
    let mut value = cell;
    for part in path.split('.') {
        let index = node
            .children
            .keys()
            .position(|key| key == part)
            .ok_or_else(|| Error::Invalid("missing test path".into()))?;
        node = node
            .children
            .get(part)
            .ok_or_else(|| Error::Invalid("missing test node".into()))?;
        let Cell::Struct(children) = value else {
            return Err(Error::Invalid("expected test struct".into()));
        };
        value = children
            .get_mut(index)
            .ok_or_else(|| Error::Invalid("missing test slot".into()))?;
    }
    Ok(value)
}

#[test]
fn row_roundtrip_keeps_occurrences_empty_collections_and_absent_objects() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{
        "dns.answers":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"},"data":{"cardinality":"scalar"}}},
        "process.pid":{"cardinality":"scalar"},"process.name":{"cardinality":"scalar"},
        "entity.raw.evidence":{"raw_type":"json","cardinality":"scalar"}
    }}))?;
    for raw in [br#"{}"#.as_slice(),br#"{"process":{}}"#.as_slice(),
        br#"{"dns":{"answers":[]},"entity":{"raw":{"evidence":null}}}"#.as_slice(),
        br#"{"dns":{"answers":[{"name":"one","data":"x"},{"name":"two","data":"x"}]},"process":{"pid":9223372036854775807}}"#.as_slice(),
        br#"{"process":{"pid":9.007199254740993e15},"entity":{"raw":{"evidence":{"n":1e400,"empty":[],"nil":null}}}}"#.as_slice()] {
        roundtrip(&plan,raw)?;
    }
    let (layout, mut absent) = roundtrip(&plan, br#"{}"#)?;
    assert!(matches!(
        at_mut(&layout, &mut absent, "process")?,
        Cell::Missing
    ));
    let (_, mut empty) = roundtrip(&plan, br#"{"process":{}}"#)?;
    assert!(matches!(
        at_mut(&layout, &mut empty, "process")?,
        Cell::Struct(_)
    ));
    Ok(())
}

#[test]
fn literals_and_heterogeneous_dictionary_values_remain_typed_and_exact() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{
        "container.labels":{"cardinality":"scalar","dictionary_values":"string"},
        "dll.pe.go_imports":{"cardinality":"scalar","fields":{"known":{"flattened_value":"string","cardinality":"scalar"}}}
    }}))?;
    let raw=br#"{"container":{"labels":{"literal.key":["x","x"],"empty":[]}},"dll":{"pe":{"go_imports":{"known":"yes","number":1e400,"nested.key":{"nil":null,"items":[false,9007199254740993,"x"]}}}}}"#;
    let (layout, mut cell) = roundtrip(&plan, raw)?;
    assert!(matches!(
        at_mut(&layout, &mut cell, "dll.pe.go_imports")?,
        Cell::Dictionary(_)
    ));
    Ok(())
}

#[test]
fn date_pairs_keyword_tuples_and_geo_point_forms_keep_their_shapes() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{
        "event.created":{"date_pair":true},"event.ingested":{"date_encoding":"epoch_millis","cardinality":"scalar"},
        "process.args":{"cardinality":"array","keyword_tuple":["string","string"]},
        "client.geo.location":{"cardinality":"scalar"},"source.geo.location":{"cardinality":"array"}
    }}))?;
    for raw in [
        br#"{"event":{"created":[1767225600000,"2026-01-01T00:00:00Z"],"ingested":1.7672256e12},"process":{"args":["curl","curl"]},"client":{"geo":{"location":[2.35,48.85]}},"source":{"geo":{"location":[{"lat":48.85,"lon":2.35},{"type":"Point","coordinates":[3,4,1e400]},"u4pruydqqvj"]}}}"#.as_slice(),
        br#"{"event":{"created":"2026-01-01T00:00:00Z"},"client":{"geo":{"location":{"type":"Point","coordinates":[3,4]}}}}"#.as_slice()
    ] {roundtrip(&plan,raw)?;}
    Ok(())
}

#[test]
fn native_scalar_and_array_branches_share_layout_without_losing_exact_numbers() -> Result<(), Error>
{
    let plan = plan(json!({"format_version":1,"fields":{
        "event.action":{"cardinality":"scalar","allowed_values":["a","b"]},
        "cloud.entity.attributes.managed":{"cardinality":"scalar"},
        "client.ip":{"cardinality":"scalar"},"gen_ai.request.frequency_penalty":{"cardinality":"scalar"}
    },"variant":{"field":"event.action","cases":{
        "a":{"fields":{"process.name":{"cardinality":"scalar"}}},
        "b":{"fields":{"process.name":{"cardinality":"array"}}}
    }}}))?;
    for raw in [
        br#"{"event":{"action":"a"},"process":{"name":"curl"},"cloud":{"entity":{"attributes":{"managed":false}}},"client":{"ip":"2001:db8::1"},"gen_ai":{"request":{"frequency_penalty":1e400}}}"#.as_slice(),
        br#"{"event":{"action":"b"},"process":{"name":["curl","curl"]},"gen_ai":{"request":{"frequency_penalty":0.100000000000000001}}}"#.as_slice()
    ] {roundtrip(&plan,raw)?;}
    Ok(())
}

#[test]
fn corruption_and_unrepresented_fields_are_refused_without_lossy_output() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{
        "process.pid":{"cardinality":"scalar"},"process.name":{"cardinality":"array"},
        "entity.raw.evidence":{"raw_type":"json","cardinality":"scalar"},
        "container.labels":{"cardinality":"scalar","dictionary_values":"string"}
    }}))?;
    let (layout,cell)=roundtrip(&plan,br#"{"process":{"pid":42,"name":["curl"]},"entity":{"raw":{"evidence":{"a":1}}},"container":{"labels":{"key":"v"}}}"#)?;
    let codec = Rows::new(&layout, RowLimits::default())?;
    for replacement in [Cell::Missing, Cell::Null, Cell::Text("bad".into())] {
        let mut changed = cell.clone();
        let Cell::List(items) = at_mut(&layout, &mut changed, "process.name")? else {
            return Err(Error::Invalid("expected list".into()));
        };
        items.push(replacement);
        if !matches!(items.last(), Some(Cell::Text(_))) {
            assert!(codec.decode(&changed).is_err());
        }
    }
    let mut changed = cell.clone();
    let Cell::Number(value) = at_mut(&layout, &mut changed, "process.pid")? else {
        return Err(Error::Invalid("expected number".into()));
    };
    value.token = Some("43".into());
    assert!(codec.decode(&changed).is_err());
    for invalid in ["{", "{\"a\":1,\"a\":2}"] {
        let mut changed = cell.clone();
        *at_mut(&layout, &mut changed, "entity.raw.evidence")? = Cell::Opaque(invalid.into());
        assert!(codec.decode(&changed).is_err());
    }
    let mut changed = cell.clone();
    let Cell::Dictionary(entries) = at_mut(&layout, &mut changed, "container.labels")? else {
        return Err(Error::Invalid("expected dictionary".into()));
    };
    entries.push(("key".into(), Dynamic::Text("other".into())));
    assert!(codec.decode(&changed).is_err());
    let mut changed = cell.clone();
    let Cell::Struct(fields) = &mut changed else {
        return Err(Error::Invalid("expected root".into()));
    };
    fields.push(Cell::Missing);
    assert!(codec.decode(&changed).is_err());
    assert!(
        codec
            .encode(&RawDocument::parse(
                br#"{"process":{"pid":42,"unrepresented":"must not disappear"}}"#
            )?)
            .is_err()
    );
    assert!(
        codec
            .encode(&RawDocument::parse(br#"{"process":{"pid":"42"}}"#)?)
            .is_err()
    );
    Ok(())
}

#[test]
fn row_limits_bound_schema_expansion_depth_and_complete_json_bytes() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{"process.pid":{"cardinality":"scalar"}}}))?;
    let raw = br#"{"process":{"pid":1}}"#;
    let doc = RawDocument::parse(raw)?;
    let (layout, cell) = roundtrip(&plan, raw)?;
    let exact = RowLimits {
        max_cells: 3,
        max_depth: 2,
        max_bytes: raw.len(),
    };
    let codec = Rows::new(&layout, exact)?;
    codec.encode(&doc)?;
    assert_eq!(codec.decode(&cell)?, String::from_utf8_lossy(raw));
    for limits in [
        RowLimits {
            max_cells: 2,
            ..exact
        },
        RowLimits {
            max_depth: 1,
            ..exact
        },
        RowLimits {
            max_bytes: raw.len() - 1,
            ..exact
        },
    ] {
        let codec = Rows::new(&layout, limits)?;
        assert!(codec.encode(&doc).is_err());
        assert!(codec.decode(&cell).is_err());
    }
    assert!(
        Rows::new(
            &layout,
            RowLimits {
                max_cells: 0,
                ..exact
            }
        )
        .is_err()
    );
    assert!(
        Rows::new(
            &layout,
            RowLimits {
                max_depth: 65,
                ..exact
            }
        )
        .is_err()
    );
    Ok(())
}

fn wrapped(path: &str, value: &str) -> Result<String, Error> {
    let mut value = value.to_owned();
    for segment in path.rsplit('.') {
        value = format!("{{{}:{value}}}", serde_json::to_string(segment)?);
    }
    Ok(value)
}

#[test]
fn every_declared_ecs_type_roundtrips_and_refuses_untyped_null() -> Result<(), Error> {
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
        let plan = plan(json!({"format_version":1,"fields":fields}))?;
        let layout = Layout::compile(&plan.mapping_shape()?)?;
        let native = layout
            .node(&path)
            .and_then(|node| node.field.as_ref())
            .ok_or_else(|| Error::Invalid("missing native shape".into()))?;
        let value = match kind.as_str() {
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
            other => return Err(Error::Invalid(format!("uncovered declared type {other}"))),
        };
        let value = if native.cardinality == ecspect_core::validation::MappingCardinality::Array {
            format!("[{value},{value}]")
        } else {
            value.to_owned()
        };
        let raw = wrapped(&path, &value)?;
        roundtrip(&plan, raw.as_bytes())
            .map_err(|e| Error::Invalid(format!("{kind} at {path}: {e}")))?;
        let invalid = wrapped(&path, "null")?;
        let document = RawDocument::parse(invalid.as_bytes())?;
        assert!(
            !plan.validate(&document).is_empty(),
            "{kind} unexpectedly admits null"
        );
        assert!(
            Rows::new(&layout, RowLimits::default())?
                .encode(&document)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn nested_object_and_flattened_arrays_do_not_merge_occurrences() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{
        "dll.pe.sections":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}},
        "dll.pe.go_imports":{"cardinality":"array"},
        "entity.raw.evidence":{"raw_type":"json","cardinality":"scalar"}
    }}))?;
    for raw in [
        br#"{"dll":{"pe":{"sections":[{}, {"name":"first"},{"name":"first"}],"go_imports":[{}, {"literal.key":[1e400,null]},{"literal.key":false}]}},"entity":{"raw":{"evidence":[null,true,1e400,{"a.b":[]} ]}}}"#.as_slice(),
        br#"{"dll":{"pe":{"sections":[],"go_imports":[]}},"entity":{"raw":{"evidence":false}}}"#.as_slice()
    ] {roundtrip(&plan,raw)?;}
    Ok(())
}

#[test]
fn missing_slots_and_escaped_dictionary_bytes_count_toward_limits() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{
        "process.pid":{"cardinality":"scalar"},"process.name":{"cardinality":"scalar"},"process.command_line":{"cardinality":"scalar"}
    }}))?;
    let raw = br#"{"process":{}}"#;
    let (layout, cell) = roundtrip(&plan, raw)?;
    let exact = RowLimits {
        max_cells: 5,
        max_depth: 2,
        max_bytes: raw.len(),
    };
    let codec = Rows::new(&layout, exact)?;
    codec.encode(&RawDocument::parse(raw)?)?;
    codec.decode(&cell)?;
    let codec = Rows::new(
        &layout,
        RowLimits {
            max_cells: 4,
            ..exact
        },
    )?;
    assert!(codec.encode(&RawDocument::parse(raw)?).is_err());
    assert!(codec.decode(&cell).is_err());

    let plan = self::plan(
        json!({"format_version":1,"fields":{"container.labels":{"cardinality":"scalar","dictionary_values":"string"}}}),
    )?;
    let raw = "{\"container\":{\"labels\":{\"quoted\\\".🌍\":\"line\\n🌍\"}}}";
    let document = RawDocument::parse(raw.as_bytes())?;
    let (layout, cell) = roundtrip(&plan, raw.as_bytes())?;
    let size = document.write_compact()?.len();
    let codec = Rows::new(
        &layout,
        RowLimits {
            max_bytes: size,
            ..RowLimits::default()
        },
    )?;
    codec.encode(&document)?;
    codec.decode(&cell)?;
    let codec = Rows::new(
        &layout,
        RowLimits {
            max_bytes: size - 1,
            ..RowLimits::default()
        },
    )?;
    assert!(codec.encode(&document).is_err());
    assert!(codec.decode(&cell).is_err());
    Ok(())
}

#[test]
fn keyword_dictionary_budget_precedes_unbounded_type_scans() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{
        "container.labels":{"cardinality":"scalar","dictionary_values":"string"}
    }}))?;
    let (layout, cell) = roundtrip(&plan, br#"{"container":{"labels":{"key":"value"}}}"#)?;
    let codec = Rows::new(
        &layout,
        RowLimits {
            max_cells: 8,
            ..RowLimits::default()
        },
    )?;
    codec.decode(&cell)?;
    let mut values = vec![Dynamic::Text("x".into()); 20];
    values.push(Dynamic::Null); // invalid type beyond the permitted traversal
    let many_entries = (0..20).map(|i| (i.to_string(), Dynamic::Null)).collect();
    for entries in [vec![("key".into(), Dynamic::Array(values))], many_entries] {
        let mut corrupted = cell.clone();
        *at_mut(&layout, &mut corrupted, "container.labels")? = Cell::Dictionary(entries);
        let error = codec
            .decode(&corrupted)
            .err()
            .ok_or_else(|| Error::Invalid("oversized dictionary accepted".into()))?;
        assert!(
            error.to_string().contains("budget"),
            "type scan ran ahead of the resource bound: {error}"
        );
    }
    Ok(())
}

#[test]
fn dictionary_key_bytes_are_bounded_before_key_comparisons() -> Result<(), Error> {
    let plan = plan(json!({"format_version":1,"fields":{
        "container.labels":{"cardinality":"scalar","dictionary_values":"string"}
    }}))?;
    let (layout, mut cell) = roundtrip(&plan, br#"{"container":{"labels":{"key":"value"}}}"#)?;
    let codec = Rows::new(
        &layout,
        RowLimits {
            max_bytes: 64,
            ..RowLimits::default()
        },
    )?;
    codec.decode(&cell)?;
    let key = "k".repeat(100);
    *at_mut(&layout, &mut cell, "container.labels")? = Cell::Dictionary(vec![
        (key.clone(), Dynamic::Text("a".into())),
        (key, Dynamic::Text("b".into())),
    ]);
    let error = codec
        .decode(&cell)
        .err()
        .ok_or_else(|| Error::Invalid("oversized keys accepted".into()))?;
    assert!(
        error.to_string().contains("budget"),
        "key comparison preceded the byte bound: {error}"
    );
    Ok(())
}
