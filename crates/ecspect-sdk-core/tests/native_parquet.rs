#![cfg(feature = "analytics")]
#[path = "support/native_parquet.rs"]
mod fixture;

use ecspect_sdk_core::{
    Error, analytics::DatasetDescriptor, parquet_native::ParquetDataset, raw_document::RawDocument,
};
use fixture::{Fixture, compiled, registry};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use std::{collections::BTreeMap, fs, fs::File};

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

#[test]
fn typed_parquet_roundtrip_shares_native_descriptor_and_retains_exact_values() -> Result<(), Error>
{
    let fixture = Fixture::new()?;
    fs::write(
        fixture.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={
      "event.action"={required=true,cardinality="scalar"},
      "process.pid"={required=true,cardinality="scalar",minimum=0},
      
      "dns.answers"={cardinality="array",fields={name={cardinality="scalar"},data={cardinality="scalar"}}},
      "container.labels"={cardinality="scalar",dictionary_values="string"},
      "entity.raw.evidence"={raw_type="json",cardinality="scalar"}},variant={field="event.action",cases={a={fields={"process.name"={cardinality="scalar"}}},b={fields={"process.name"={cardinality="array"}}}}}}}"#,
    )?;
    let plan = compiled(&fixture)?;
    let input: [&[u8]; 2] = [
        br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":9223372036854775807,"name":"same"},"dns":{"answers":[{"name":"one","data":"same"},{"name":"two","data":"same"}]},"container":{"labels":{"literal.key":"v"}},"entity":{"raw":{"evidence":{"n":1e400,"empty":[],"null":null}}}}"#,
        br#"{"event":{"action":"b","dataset":"test.raw"},"process":{"pid":9.007199254740993e15,"name":["same","same"]},"dns":{"answers":[]},"container":{"labels":{}}}"#,
    ];
    // The fixture must reach the missing codec with genuinely admitted records.
    for bytes in input {
        let report = plan.validate_raw("raw", bytes)?;
        assert!(
            report.structure_valid(),
            "fixture is not admitted: {report:?}"
        );
    }
    let codec = ParquetDataset::compile(&plan)?;
    let descriptor = DatasetDescriptor::from_dataset(&plan)?;
    let (root, registry) = registry(&fixture)?;
    let first = fixture.0.join("one.parquet");
    let second = fixture.0.join("two.parquet");
    codec.write(&first, &registry, "raw", &input)?;
    codec.write(&second, &registry, "raw", &input)?;
    assert_eq!(fs::read_dir(root)?.count(), 1);
    assert_eq!(
        registry.read(descriptor.fingerprint(), &descriptor)?,
        descriptor.bytes()
    );
    let expected = input
        .iter()
        .map(|bytes| RawDocument::parse(bytes)?.write_compact())
        .collect::<Result<Vec<_>, Error>>()?;
    assert_eq!(codec.read(&first, &registry)?, expected);
    assert_eq!(codec.read(&second, &registry)?, expected);
    // Use the real Parquet reader independently of the SDK roundtrip.
    let builder = ParquetRecordBatchReaderBuilder::try_new(File::open(&first)?)
        .map_err(|e| invalid(e.to_string()))?;
    let metadata = builder.metadata().file_metadata();
    assert_eq!(metadata.num_rows(), 2);
    let mut keys = BTreeMap::new();
    for entry in metadata.key_value_metadata().into_iter().flatten() {
        assert!(
            keys.insert(entry.key.as_str(), entry.value.as_deref())
                .is_none()
        );
    }
    assert_eq!(
        keys.get("ecspect.native.descriptor"),
        Some(&Some(descriptor.fingerprint()))
    );
    assert_eq!(keys.get("ecspect.native.selection"), Some(&Some("raw")));
    assert!(keys.contains_key("ecspect.native.layout"));
    assert!(!keys.keys().any(|name| name.contains("json_schema")));
    let columns = metadata.schema_descr().columns();
    assert!(
        columns
            .iter()
            .any(|column| column.path().parts().iter().any(|s| s == "pid")
                && column.physical_type() == parquet::basic::Type::INT64)
    );
    let batches = builder
        .build()
        .map_err(|e| invalid(e.to_string()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| invalid(e.to_string()))?;
    assert_eq!(batches.iter().map(|b| b.num_rows()).sum::<usize>(), 2);
    Ok(())
}

#[test]
fn native_parquet_refuses_invalid_records_and_preserves_an_existing_file() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let plan = compiled(&fixture)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&fixture)?;
    let destination = fixture.0.join("data.parquet");
    let invalid_row = br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":-1}}"#;
    assert!(
        codec
            .write(&destination, &registry, "raw", &[invalid_row])
            .is_err()
    );
    assert!(!destination.exists());
    let valid = br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":42}}"#;
    assert!(
        codec
            .write(&destination, &registry, "unknown", &[valid])
            .is_err()
    );
    assert!(!destination.exists());
    codec.write(&destination, &registry, "raw", &[valid])?;
    let before = fs::read(&destination)?;
    assert!(
        codec
            .write(&destination, &registry, "raw", &[valid])
            .is_err()
    );
    assert_eq!(fs::read(&destination)?, before);
    Ok(())
}
