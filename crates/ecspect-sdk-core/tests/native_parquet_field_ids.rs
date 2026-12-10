#![cfg(feature = "analytics")]
#[path = "support/native_parquet.rs"]
mod fixture;
use arrow_schema::{DataType, Field, Fields, Schema};
use ecspect_sdk_core::{
    Error,
    parquet_native::{ParquetDataset, arrow_schema::ArrowPlan, layout::Layout},
    raw_document::RawDocument,
};
use fixture::{Fixture, compiled, registry};
use parquet::{
    arrow::arrow_reader::ParquetRecordBatchReaderBuilder, basic::Repetition, schema::types::Type,
};
use std::{collections::BTreeMap, fs, sync::Arc};
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
// Synthetic published-table fixture only. Production allocation belongs to Iceberg.
fn published(fields: &Fields, next: &mut i32, reverse: bool) -> Fields {
    let mut result = Vec::new();
    for field in fields {
        let id = *next;
        *next += 1;
        let kind = match field.data_type() {
            DataType::Struct(children) => DataType::Struct(published(children, next, reverse)),
            DataType::List(element) => {
                let entries = published(&vec![element.clone()].into(), next, false);
                DataType::List(entries[0].clone())
            }
            other => other.clone(),
        };
        let mut meta = field.metadata().clone();
        meta.insert("PARQUET:field_id".into(), id.to_string());
        result.push(Arc::new(
            Field::new(field.name(), kind, field.is_nullable()).with_metadata(meta),
        ));
    }
    if reverse {
        result.reverse();
    }
    result.into()
}
fn arrow_ids(fields: &Fields, prefix: &str, out: &mut BTreeMap<String, i32>) -> Result<(), Error> {
    for field in fields {
        let path = format!("{prefix}/{}", field.name());
        let id = field
            .metadata()
            .get("PARQUET:field_id")
            .ok_or_else(|| invalid("fixture ID absent"))?
            .parse()
            .map_err(|_| invalid("fixture ID invalid"))?;
        assert!(out.insert(path.clone(), id).is_none());
        match field.data_type() {
            DataType::Struct(children) => arrow_ids(children, &path, out)?,
            DataType::List(element) => arrow_ids(&vec![element.clone()].into(), &path, out)?,
            _ => {}
        }
    }
    Ok(())
}
fn parquet_ids(node: &Type, prefix: &str, out: &mut BTreeMap<String, i32>) -> Result<(), Error> {
    let info = node.get_basic_info();
    let synthetic_list = !info.has_id()
        && info.has_repetition()
        && info.repetition() == Repetition::REPEATED
        && node.name() == "list";
    let path = if synthetic_list {
        prefix.into()
    } else {
        format!("{prefix}/{}", node.name())
    };
    if !synthetic_list {
        if !info.has_id() {
            return Err(invalid(format!("missing file ID at {path}")));
        }
        assert!(out.insert(path.clone(), info.id()).is_none());
    }
    if node.is_group() {
        for child in node.get_fields() {
            parquet_ids(child, &path, out)?;
        }
    }
    Ok(())
}
const DOC: &[u8] = br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":9223372036854775807},"dns":{"answers":[{"name":"one","data":"same"},{"name":"two","data":"same"}]}}"#;
#[test]
fn published_ids_reach_every_file_field_and_survive_table_reordering() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={cardinality="scalar"},"process.pid"={cardinality="scalar"},"dns.answers"={cardinality="array",fields={name={cardinality="scalar"},data={cardinality="scalar"}}}}}}"#,
    )?;
    let plan = compiled(&f)?;
    assert!(plan.validate_raw("raw", DOC)?.structure_valid());
    let native = ArrowPlan::compile(&Layout::compile(&plan.mapping_shape()?)?)?.schema;
    let table = Schema::new(published(native.fields(), &mut 10, true));
    let codec = ParquetDataset::compile_with_table_schema(&plan, &table)?;
    let (_, registry) = registry(&f)?;
    let file = f.0.join("bound.parquet");
    codec.write(&file, &registry, "raw", &[DOC])?;
    let reopened = ParquetDataset::compile_with_table_schema(
        &plan,
        &Schema::new(published(native.fields(), &mut 10, false)),
    )?;
    assert_eq!(
        reopened.read(&file, &registry)?,
        vec![RawDocument::parse(DOC)?.write_compact()?]
    );
    #[cfg(target_os = "linux")]
    {
        use ecspect_sdk_core::parquet_native::clustering::{BatchOrder, ClusteringPolicy};
        let files = codec.write_batch(
            &f.0.join("bound-append"),
            &registry,
            "raw",
            &[DOC, DOC],
            BatchOrder::EventTime {
                policy: ClusteringPolicy::new(1, None)?,
                event_micros: &[7, 7],
            },
        )?;
        assert_eq!(files.len(), 2);
        let expected = vec![RawDocument::parse(DOC)?.write_compact()?];
        for part in files {
            assert_eq!(reopened.read(&part, &registry)?, expected);
        }
    }
    let reader = ParquetRecordBatchReaderBuilder::try_new(fs::File::open(&file)?)
        .map_err(|e| invalid(e.to_string()))?;
    let mut expected = BTreeMap::new();
    arrow_ids(table.fields(), "", &mut expected)?;
    let mut actual = BTreeMap::new();
    for field in reader
        .metadata()
        .file_metadata()
        .schema_descr()
        .root_schema()
        .get_fields()
    {
        parquet_ids(field, "", &mut actual)?;
    }
    assert_eq!(actual, expected);
    assert!(actual.keys().any(|path| path.contains("/items/element/")));
    let wrong = Schema::new(published(native.fields(), &mut 1000, false));
    let wrong_reader = ParquetDataset::compile_with_table_schema(&plan, &wrong)?;
    assert!(wrong_reader.read(&file, &registry).is_err());
    assert!(
        ParquetDataset::compile(&plan)?
            .read(&file, &registry)
            .is_err()
    );
    Ok(())
}
#[test]
fn missing_duplicate_and_unbound_ids_are_not_admitted_as_a_table_file() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let native = ArrowPlan::compile(&Layout::compile(&plan.mapping_shape()?)?)?.schema;
    let table = Schema::new(published(native.fields(), &mut 10, false));
    let codec = ParquetDataset::compile_with_table_schema(&plan, &table)?;
    assert!(ParquetDataset::compile_with_table_schema(&plan, &native).is_err());
    let mut duplicate = table
        .fields()
        .iter()
        .map(|f| f.as_ref().clone())
        .collect::<Vec<_>>();
    assert!(duplicate.len() > 1);
    let meta = duplicate[0].metadata().clone();
    duplicate[1] = duplicate[1].clone().with_metadata(meta);
    assert!(ParquetDataset::compile_with_table_schema(&plan, &Schema::new(duplicate)).is_err());
    let plain = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let file = f.0.join("unbound.parquet");
    let doc = br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":42}}"#;
    plain.write(&file, &registry, "raw", &[doc])?;
    assert_eq!(
        plain.read(&file, &registry)?,
        vec![RawDocument::parse(doc)?.write_compact()?]
    );
    assert!(codec.read(&file, &registry).is_err());
    Ok(())
}
