#![cfg(feature = "analytics")]
#[path = "support/native_parquet.rs"]
mod fixture;
use ecspect_sdk_core::{
    Error,
    analytics::selection::FieldSelection,
    catalogue::Catalogue,
    dataset::DatasetPlan,
    descriptor_store::DescriptorRegistry,
    parquet_native::{
        ParquetDataset,
        records::{BatchLimits, RecordCodec},
    },
    raw_document::RawDocument,
};
use parquet::file::reader::{FileReader, SerializedFileReader};
use serde_json::{Value, json};
use std::{fs, path::Path, sync::OnceLock};

const FIELDS: &[&str] = &[
    "@timestamp",
    "ecs.version",
    "ecspect.activity",
    "ecspect.class",
    "event.category",
    "event.code",
    "event.dataset",
    "event.id",
    "event.kind",
    "event.original",
    "host.name",
    "process.entity_id",
    "process.executable",
    "process.pid",
];
fn selected(fields: &[&str]) -> FieldSelection {
    FieldSelection {
        fields: fields.iter().map(|s| (*s).into()).collect(),
        subtrees: Vec::new(),
    }
}
fn sysmon() -> Result<&'static DatasetPlan, Error> {
    static PLAN: OnceLock<Result<DatasetPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
            .ok_or_else(|| Error::Invalid("native catalogue required".into()))?;
        DatasetPlan::compile(
            &Catalogue::load(Path::new(&root))?,
            "release",
            "datasets/pipeline/sysmon_process_access",
        )
    })
    .as_ref()
    .map_err(|e| Error::Invalid(e.to_string()))
}
fn document() -> Result<Value, Error> {
    Ok(serde_json::from_str(include_str!(
        "sysmon-normalized.json"
    ))?)
}
fn metrics(path: &Path) -> Result<Value, Error> {
    let bytes = fs::read(path)?;
    let tail = bytes
        .get(bytes.len().saturating_sub(8)..bytes.len().saturating_sub(4))
        .ok_or_else(|| Error::Invalid("missing footer size".into()))?;
    let footer = u32::from_le_bytes(
        tail.try_into()
            .map_err(|_| Error::Invalid("footer length".into()))?,
    );
    let reader = SerializedFileReader::new(fs::File::open(path)?)
        .map_err(|e| Error::Invalid(e.to_string()))?;
    Ok(json!({"bytes":bytes.len(),"footer_bytes":footer,
        "physical_columns":reader.metadata().file_metadata().schema_descr().num_columns()}))
}

#[test]
fn sysmon_projection_is_lossless_smaller_and_shares_the_native_descriptor() -> Result<(), Error> {
    let f = fixture::Fixture::new()?;
    let (_, registry) = fixture::registry(&f)?;
    let plan = sysmon()?;
    let request = selected(FIELDS);
    let narrow = ParquetDataset::compile_selected(plan, &request)?;
    let full = ParquetDataset::compile(plan)?;
    let one = document()?;
    let mut two = one.clone();
    two["event"]["id"] = json!("second");
    two["process"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("process object".into()))?
        .remove("pid");
    let bytes = [serde_json::to_vec(&one)?, serde_json::to_vec(&two)?];
    let rows = bytes.iter().map(Vec::as_slice).collect::<Vec<_>>();
    let small = f.0.join("selected.parquet");
    let large = f.0.join("full.parquet");
    narrow.write(&small, &registry, "process_access", &rows)?;
    full.write(&large, &registry, "process_access", &rows)?;
    let read = narrow.read(&small, &registry)?;
    assert_eq!(
        read.iter()
            .map(|s| serde_json::from_str::<Value>(s))
            .collect::<Result<Vec<_>, _>>()?,
        [one, two]
    );
    assert_eq!(fs::read_dir(f.0.join("registry"))?.count(), 1);
    assert!(full.read(&small, &registry).is_err());
    assert!(narrow.read(&large, &registry).is_err());
    let before = metrics(&large)?;
    let after = metrics(&small)?;
    assert!(after["physical_columns"].as_u64() < before["physical_columns"].as_u64());
    assert!(after["bytes"].as_u64() < before["bytes"].as_u64());
    println!(
        "PROJECTION_METRICS {}",
        json!({"dataset_fields":plan.mapping_shape()?.fields().len(),
        "selected_roots":FIELDS.len(),"rows":2,"full":before,"selected":after})
    );
    Ok(())
}

#[test]
fn projection_refuses_extra_values_and_keeps_full_dataset_validation() -> Result<(), Error> {
    let plan = sysmon()?;
    let request = selected(FIELDS);
    let narrow = RecordCodec::compile_selected(plan, &request, BatchLimits::default())?;
    let mut extra = document()?;
    extra["process"]["name"] = json!("unselected");
    let bytes = serde_json::to_vec(&extra)?;
    assert!(
        plan.validate_raw("process_access", &bytes)?
            .structure_valid()
    );
    assert!(
        RecordCodec::compile(plan, BatchLimits::default())?
            .prepare("process_access", &[&bytes])
            .is_ok()
    );
    assert!(narrow.prepare("process_access", &[&bytes]).is_err());
    let mut without_dataset = document()?;
    without_dataset["event"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("event object".into()))?
        .remove("dataset");
    let fields = FIELDS
        .iter()
        .copied()
        .filter(|p| *p != "event.dataset")
        .collect::<Vec<_>>();
    let omitted = RecordCodec::compile_selected(plan, &selected(&fields), BatchLimits::default())?;
    assert!(
        omitted
            .prepare("process_access", &[&serde_json::to_vec(&without_dataset)?])
            .is_err()
    );
    Ok(())
}

fn structured() -> Result<(fixture::Fixture, DatasetPlan), Error> {
    let f = fixture::Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={
        "event.action"={required=true,cardinality="scalar"},
        "process.pid"={required=true,cardinality="scalar",minimum=0},
        "process.name"={cardinality="scalar"},
        "dns.answers"={cardinality="array",fields={name={cardinality="scalar"},data={cardinality="scalar"}}},
        "container.labels"={cardinality="scalar",dictionary_values="string"},
        "entity.raw.evidence"={raw_type="json",cardinality="scalar"}
    }}}"#,
    )?;
    let plan = fixture::compiled(&f)?;
    Ok((f, plan))
}
#[test]
fn selected_paths_refuse_unknown_overlapping_and_atomic_descendants() -> Result<(), Error> {
    let (_f, plan) = structured()?;
    ParquetDataset::compile_selected(
        &plan,
        &selected(&["event.action", "event.dataset", "process.pid"]),
    )?;
    for fields in [
        &["process.unknown"][..],
        &["container.labels.literal.key"][..],
        &["entity.raw.evidence.child"][..],
    ] {
        assert!(ParquetDataset::compile_selected(&plan, &selected(fields)).is_err());
    }
    assert!(
        ParquetDataset::compile_selected(
            &plan,
            &FieldSelection {
                fields: vec!["process.pid".into()],
                subtrees: vec!["process".into()]
            }
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn selected_files_preserve_array_occurrences_atomic_payloads_and_exact_numbers() -> Result<(), Error>
{
    let (f, plan) = structured()?;
    let (_, registry) = fixture::registry(&f)?;
    let fields = [
        "container.labels",
        "dns.answers.name",
        "entity.raw.evidence",
        "event.action",
        "event.dataset",
        "process.pid",
    ];
    let codec = ParquetDataset::compile_selected(&plan, &selected(&fields))?;
    let raw=br#"{"container":{"labels":{"literal.key":"value"}},"dns":{"answers":[{"name":"first"},{"name":"second"}]},"entity":{"raw":{"evidence":{"a.b":{"n":1e400}}}},"event":{"action":"a","dataset":"test.raw"},"process":{"pid":9007199254740993}}"#;
    let path = f.0.join("structured.parquet");
    codec.write(&path, &registry, "raw", &[raw])?;
    assert_eq!(
        codec.read(&path, &registry)?,
        [RawDocument::parse(raw)?.write_compact()?]
    );
    drop(registry);
    let reopened = DescriptorRegistry::open(&f.0.join("registry"))?;
    assert_eq!(
        codec.read(&path, &reopened)?,
        [RawDocument::parse(raw)?.write_compact()?]
    );
    Ok(())
}
