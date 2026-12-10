#![cfg(all(feature = "analytics", target_os = "linux"))]
#[path = "support/native_parquet.rs"]
mod fixture;
use ecspect_sdk_core::{parquet_native::ParquetDataset, raw_document::RawDocument};
use fixture::{Fixture, compiled, registry};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use std::{error::Error as StdError, fmt, fs};

#[derive(Debug)]
enum TestError {
    Sdk(ecspect_sdk_core::Error),
    Io(std::io::Error),
    Parquet(parquet::errors::ParquetError),
    MissingStatistics,
    Cluster(ecspect_sdk_core::parquet_native::clustering::ClusterError),
}
impl fmt::Display for TestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sdk(e) => write!(f, "SDK fixture: {e}"),
            Self::Io(e) => write!(f, "fixture I/O: {e}"),
            Self::Parquet(e) => write!(f, "Parquet footer: {e}"),
            Self::Cluster(e) => write!(f, "clustering: {e}"),
            Self::MissingStatistics => f.write_str("required fixture statistics missing"),
        }
    }
}
impl StdError for TestError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Sdk(e) => Some(e),
            Self::Io(e) => Some(e),
            Self::Parquet(e) => Some(e),
            Self::MissingStatistics => None,
            Self::Cluster(e) => Some(e),
        }
    }
}
impl From<ecspect_sdk_core::Error> for TestError {
    fn from(e: ecspect_sdk_core::Error) -> Self {
        Self::Sdk(e)
    }
}
impl From<std::io::Error> for TestError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<parquet::errors::ParquetError> for TestError {
    fn from(e: parquet::errors::ParquetError) -> Self {
        Self::Parquet(e)
    }
}

#[test]
fn clustered_files_preserve_rows_and_have_disjoint_observed_bounds() -> Result<(), TestError> {
    use ecspect_sdk_core::parquet_native::clustering::{BatchOrder, ClusteringPolicy};
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let keys = (0..1024_i64)
        .step_by(2)
        .chain((1..1024_i64).step_by(2))
        .collect::<Vec<_>>();
    let policy = ClusteringPolicy::new(256, None)?;
    let document = |key| {
        format!(r#"{{"event":{{"action":"a","dataset":"test.raw"}},"process":{{"pid":{key}}}}}"#)
    };
    let docs = keys.iter().copied().map(document).collect::<Vec<_>>();
    let export = std::env::var_os("ECSPECT_CLUSTER_OUTPUT").map(std::path::PathBuf::from);
    if let Some(path) = &export {
        fs::create_dir(path)?;
        let arrival = path.join("arrival");
        fs::create_dir(&arrival)?;
        for (part, chunk) in docs.chunks(256).enumerate() {
            let rows = chunk.iter().map(|r| r.as_bytes()).collect::<Vec<_>>();
            let file = arrival.join(format!("{part}.parquet"));
            codec.write(&file, &registry, "raw", &rows)?;
            let expected = rows
                .iter()
                .map(|r| RawDocument::parse(r)?.write_compact())
                .collect::<Result<Vec<_>, _>>()?;
            assert_eq!(codec.read(&file, &registry)?, expected);
        }
    }
    let documents = docs.iter().map(|d| d.as_bytes()).collect::<Vec<_>>();
    let files = codec.write_batch(
        &f.0.join("clustered"),
        &registry,
        "raw",
        &documents,
        BatchOrder::EventTime {
            policy,
            event_micros: &keys,
        },
    )?;
    assert_eq!(files.len(), 4);
    for (part, file) in files.into_iter().enumerate() {
        let expected = (part * 256..(part + 1) * 256)
            .map(|key| {
                let document = document(key as i64);
                RawDocument::parse(document.as_bytes())?.write_compact()
            })
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(codec.read(&file, &registry)?, expected);
        let reader = ParquetRecordBatchReaderBuilder::try_new(fs::File::open(&file)?)?;
        let column = reader
            .metadata()
            .row_group(0)
            .columns()
            .iter()
            .find(|c| c.column_path().string() == "process.value.pid.value.value")
            .ok_or(TestError::MissingStatistics)?;
        let statistics = column.statistics().ok_or(TestError::MissingStatistics)?;
        assert_eq!(
            statistics.min_bytes_opt(),
            Some(((part * 256) as i64).to_le_bytes().as_slice())
        );
        assert_eq!(
            statistics.max_bytes_opt(),
            Some(((part * 256 + 255) as i64).to_le_bytes().as_slice())
        );
        assert_eq!(statistics.null_count_opt(), Some(0));
        if let Some(path) = &export {
            fs::copy(&file, path.join(format!("{part}.parquet")))?;
        }
    }
    Ok(())
}

impl From<ecspect_sdk_core::parquet_native::clustering::ClusterError> for TestError {
    fn from(e: ecspect_sdk_core::parquet_native::clustering::ClusterError) -> Self {
        Self::Cluster(e)
    }
}
