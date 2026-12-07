#![cfg(feature = "analytics")]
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
    MissingOutput,
}
impl fmt::Display for TestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sdk(e) => write!(f, "SDK fixture: {e}"),
            Self::Io(e) => write!(f, "fixture I/O: {e}"),
            Self::Parquet(e) => write!(f, "Parquet footer: {e}"),
            Self::MissingOutput => f.write_str("fixture output required"),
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
            Self::MissingStatistics | Self::MissingOutput => None,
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
fn statistics_keep_exact_rows_observed_nulls_and_exclude_repeated_leaves() -> Result<(), TestError>
{
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={cardinality="scalar"},"process.pid"={cardinality="scalar"},"dns.answers"={cardinality="array",fields={name={cardinality="scalar"}}}}}}"#,
    )?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let rows: [&[u8];3] = [
        br#"{"event":{"action":"z","dataset":"test.raw"},"process":{"pid":9},"dns":{"answers":[{"name":"x"},{"name":"y"}]}}"#,
        br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":1},"dns":{"answers":[]}}"#,
        br#"{"event":{"dataset":"test.raw"},"process":{"pid":5}}"#,
    ];
    let file = f.0.join("stats.parquet");
    codec.write(&file, &registry, "raw", &rows)?;
    let expected = rows
        .iter()
        .map(|r| RawDocument::parse(r)?.write_compact())
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(codec.read(&file, &registry)?, expected);
    let reader = ParquetRecordBatchReaderBuilder::try_new(fs::File::open(&file)?)?;
    let mut action = false;
    let mut pid = false;
    let mut repeated = false;
    for group in reader.metadata().row_groups() {
        for column in group.columns() {
            let desc = column.column_descr();
            if desc.max_rep_level() > 0 {
                repeated = true;
                assert!(column.statistics().is_none());
                continue;
            }
            if column.column_path().string() == "event.value.action.value" {
                let stats = column.statistics().ok_or(TestError::MissingStatistics)?;
                assert_eq!(stats.null_count_opt(), Some(1));
                assert_eq!(stats.min_bytes_opt(), Some(b"a".as_slice()));
                assert_eq!(stats.max_bytes_opt(), Some(b"z".as_slice()));
                action = true;
            }
            if column.column_path().string() == "process.value.pid.value.value" {
                let stats = column.statistics().ok_or(TestError::MissingStatistics)?;
                assert_eq!(stats.null_count_opt(), Some(0));
                assert_eq!(stats.min_bytes_opt(), Some(1_i64.to_le_bytes().as_slice()));
                assert_eq!(stats.max_bytes_opt(), Some(9_i64.to_le_bytes().as_slice()));
                pid = true;
            }
        }
    }
    assert!(
        action && pid && repeated,
        "fixture must exercise each admitted profile"
    );
    Ok(())
}

#[test]
fn long_text_statistics_are_omitted_and_short_bounds_stay_exact() -> Result<(), TestError> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    for (index, (text, bounded)) in [
        ("é".repeat(32), true),
        ("é".repeat(512), false),
        ("\u{10ffff}".repeat(512), false),
    ]
    .into_iter()
    .enumerate()
    {
        let input = format!(
            "{{\"event\":{{\"action\":\"{text}\",\"dataset\":\"test.raw\"}},\"process\":{{\"pid\":7}}}}"
        );
        let file = f.0.join(format!("text-{index}.parquet"));
        codec.write(&file, &registry, "raw", &[input.as_bytes()])?;
        assert_eq!(
            codec.read(&file, &registry)?,
            vec![RawDocument::parse(input.as_bytes())?.write_compact()?]
        );
        let reader = ParquetRecordBatchReaderBuilder::try_new(fs::File::open(&file)?)?;
        let column = reader
            .metadata()
            .row_group(0)
            .columns()
            .iter()
            .find(|c| c.column_path().string() == "event.value.action.value")
            .ok_or(TestError::MissingStatistics)?;
        if bounded {
            let stats = column.statistics().ok_or(TestError::MissingStatistics)?;
            assert_eq!(stats.min_bytes_opt(), Some(text.as_bytes()));
            assert_eq!(stats.max_bytes_opt(), Some(text.as_bytes()));
            assert_eq!(stats.null_count_opt(), Some(0));
        } else {
            assert!(
                column.statistics().is_none(),
                "long UTF-8 bounds must be omitted"
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "exports owned writer files for live importer qualification; requires ECSPECT_STATS_OUTPUT"]
fn export_statistics_fixture() -> Result<(), TestError> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let output = std::env::var_os("ECSPECT_STATS_OUTPUT").ok_or(TestError::MissingOutput)?;
    let output = std::path::PathBuf::from(output);
    fs::create_dir(&output)?;
    for part in 0..4 {
        let docs = (part*256..(part+1)*256).map(|i|format!("{{\"event\":{{\"action\":\"a\",\"dataset\":\"test.raw\"}},\"process\":{{\"pid\":{i}}}}}" )).collect::<Vec<_>>();
        let refs = docs.iter().map(|d| d.as_bytes()).collect::<Vec<_>>();
        let file = output.join(format!("{part}.parquet"));
        codec.write(&file, &registry, "raw", &refs)?;
        let expected = refs
            .iter()
            .map(|r| RawDocument::parse(r)?.write_compact())
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(codec.read(&file, &registry)?, expected);
    }
    Ok(())
}
