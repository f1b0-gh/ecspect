#![cfg(feature = "analytics")]
#[path = "support/native_parquet.rs"]
mod fixture;
use ecspect_sdk_core::{
    Error,
    analytics::DatasetDescriptor,
    parquet_native::{
        ParquetDataset, arrow_values,
        layout::Layout,
        physical_rows::PhysicalRows,
        rows::{RowLimits, Rows},
    },
    raw_document::RawDocument,
};
use fixture::{Fixture, compiled, registry};
use parquet::{
    arrow::{
        ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder,
        arrow_writer::ArrowWriterOptions,
    },
    basic::{Compression, Encoding, ZstdLevel},
    file::{metadata::KeyValue, properties::WriterProperties},
};
use std::{fs, process::Command};
const VALID: &[u8] = br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":42}}"#;
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
fn foreign_file(
    path: &std::path::Path,
    batches: &[arrow_array::RecordBatch],
    metadata: Vec<KeyValue>,
) -> Result<(), Error> {
    let first = batches.first().ok_or_else(|| invalid("batch required"))?;
    let properties = WriterProperties::builder()
        .set_compression(Compression::ZSTD(ZstdLevel::default()))
        .set_dictionary_enabled(false)
        .set_encoding(Encoding::PLAIN)
        .set_key_value_metadata(Some(metadata))
        .build();
    let options = ArrowWriterOptions::new()
        .with_properties(properties)
        .with_skip_arrow_metadata(true);
    let mut writer =
        ArrowWriter::try_new_with_options(fs::File::create(path)?, first.schema(), options)
            .map_err(|e| invalid(e.to_string()))?;
    for batch in batches {
        writer.write(batch).map_err(|e| invalid(e.to_string()))?;
    }
    writer.close().map_err(|e| invalid(e.to_string()))?;
    Ok(())
}
#[test]
fn truncated_magic_and_footer_size_corruption_are_refused() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let path = f.0.join("valid.parquet");
    codec.write(&path, &registry, "raw", &[VALID])?;
    let bytes = fs::read(&path)?;
    for cut in [0, 1, 4, 8, bytes.len() - 1] {
        let bad = f.0.join("bad.parquet");
        fs::write(&bad, &bytes[..cut])?;
        assert!(codec.read(&bad, &registry).is_err());
    }
    let mut bad = bytes.clone();
    bad[0] = 0;
    fs::write(f.0.join("magic.parquet"), bad)?;
    assert!(codec.read(&f.0.join("magic.parquet"), &registry).is_err());
    let mut bad = bytes;
    let end = bad.len();
    bad[end - 8..end - 4].copy_from_slice(&u32::MAX.to_le_bytes());
    fs::write(f.0.join("footer.parquet"), bad)?;
    assert!(codec.read(&f.0.join("footer.parquet"), &registry).is_err());
    Ok(())
}
#[test]
fn foreign_missing_duplicate_or_embedded_metadata_is_refused() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let path = f.0.join("valid.parquet");
    codec.write(&path, &registry, "raw", &[VALID])?;
    let builder = ParquetRecordBatchReaderBuilder::try_new(fs::File::open(&path)?)
        .map_err(|e| invalid(e.to_string()))?;
    let keys = builder
        .metadata()
        .file_metadata()
        .key_value_metadata()
        .cloned()
        .ok_or_else(|| invalid("native metadata absent"))?;
    assert!(!keys.iter().any(|k| k.key == "ARROW:schema"));
    let batches = builder
        .build()
        .map_err(|e| invalid(e.to_string()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| invalid(e.to_string()))?;
    for mode in 0..6 {
        let mut changed = keys.clone();
        match mode {
            0..=2 => {
                let key = [
                    "ecspect.native.descriptor",
                    "ecspect.native.selection",
                    "ecspect.native.layout",
                ][mode];
                let entry = changed
                    .iter_mut()
                    .find(|v| v.key == key)
                    .ok_or_else(|| invalid("key absent"))?;
                entry.value = Some("foreign".into());
            }
            3 => changed.retain(|v| v.key != "ecspect.native.descriptor"),
            4 => changed.push(changed[0].clone()),
            _ => changed.push(KeyValue::new(
                "ARROW:schema".into(),
                "not a schema".to_owned(),
            )),
        }
        let output = f.0.join(format!("metadata-{mode}.parquet"));
        foreign_file(&output, &batches, changed)?;
        assert!(codec.read(&output, &registry).is_err(), "{mode}");
    }
    Ok(())
}
#[test]
fn structurally_typed_but_dataset_invalid_values_are_rejected_on_read() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    registry.publish(&DatasetDescriptor::from_dataset(&plan)?)?;
    let layout = Layout::compile(&plan.mapping_shape()?)?;
    let document = RawDocument::parse(
        br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":-1}}"#,
    )?;
    assert!(!plan.validate("raw", &document)?.diagnostics.is_empty());
    let cell = Rows::new(&layout, RowLimits::default())?.encode(&document)?;
    let batch = PhysicalRows::new(&layout, RowLimits::default())?
        .encode(&[cell], arrow_values::Limits::default())?;
    let keys = vec![
        KeyValue::new(
            "ecspect.native.descriptor".into(),
            DatasetDescriptor::from_dataset(&plan)?
                .fingerprint()
                .to_owned(),
        ),
        KeyValue::new("ecspect.native.selection".into(), "raw".to_owned()),
        KeyValue::new(
            "ecspect.native.layout".into(),
            "ecspect-native-typed-v1".to_owned(),
        ),
    ];
    let path = f.0.join("invalid-native.parquet");
    foreign_file(&path, &[batch], keys)?;
    assert!(codec.read(&path, &registry).is_err());
    Ok(())
}
#[test]
fn empty_files_are_valid_and_registry_remains_required() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (root, registry) = registry(&f)?;
    let path = f.0.join("empty.parquet");
    codec.write(&path, &registry, "raw", &[])?;
    assert!(codec.read(&path, &registry)?.is_empty());
    let descriptor = DatasetDescriptor::from_dataset(&plan)?;
    fs::remove_file(root.join(format!("{}.json", descriptor.fingerprint())))?;
    assert!(codec.read(&path, &registry).is_err());
    Ok(())
}
#[test]
fn reopened_file_uses_retained_native_plan_in_a_fresh_process() -> Result<(), Error> {
    const CHILD: &str = "ECSPECT_PARQUET_REOPEN_ROOT";
    if let Some(root) = std::env::var_os(CHILD) {
        let root = std::path::PathBuf::from(root);
        let catalogue = ecspect_sdk_core::catalogue::Catalogue::load(&root)?;
        let plan = ecspect_sdk_core::dataset::DatasetPlan::compile(
            &catalogue,
            "release",
            "datasets/test",
        )?;
        let codec = ParquetDataset::compile(&plan)?;
        let registry =
            ecspect_sdk_core::descriptor_store::DescriptorRegistry::open(&root.join("registry"))?;
        assert_eq!(
            codec.read(&root.join("reopen.parquet"), &registry)?,
            vec![RawDocument::parse(VALID)?.write_compact()?]
        );
        return Ok(());
    }
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    codec.write(&f.0.join("reopen.parquet"), &registry, "raw", &[VALID])?;
    let result = Command::new(std::env::current_exe()?)
        .arg("reopened_file_uses_retained_native_plan_in_a_fresh_process")
        .arg("--exact")
        .arg("--nocapture")
        .env(CHILD, &f.0)
        .output()?;
    assert!(
        result.status.success(),
        "child: {} {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}
