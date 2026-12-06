#![cfg(feature = "analytics")]
#[path = "support/native_parquet.rs"]
mod fixture;
use ecspect_sdk_core::{Error, parquet_native::ParquetDataset, raw_document::RawDocument};
use fixture::{Fixture, compiled, registry};
use parquet::{
    arrow::{
        ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder,
        arrow_writer::ArrowWriterOptions,
    },
    basic::{Compression, Encoding, Type, ZstdLevel},
    file::{
        metadata::{ParquetMetaData, ParquetMetaDataReader, ParquetMetaDataWriter},
        properties::{WriterProperties, WriterVersion},
    },
};
use std::{fs, path::Path};
const VALID: &[u8] = br#"{"event":{"action":"a","dataset":"test.raw"},"process":{"pid":42}}"#;
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
fn expected() -> Result<Vec<String>, Error> {
    Ok(vec![RawDocument::parse(VALID)?.write_compact()?])
}
fn metadata(path: &Path) -> Result<ParquetMetaData, Error> {
    ParquetMetaDataReader::new()
        .parse_and_finish(&fs::File::open(path)?)
        .map_err(|e| invalid(e.to_string()))
}
fn rewrite_footer(original: &[u8], metadata: &ParquetMetaData, path: &Path) -> Result<(), Error> {
    let n = original.len();
    let footer = u32::from_le_bytes(
        original[n - 8..n - 4]
            .try_into()
            .map_err(|_| invalid("footer size"))?,
    ) as usize;
    let mut bytes = original[..n - 8 - footer].to_vec();
    ParquetMetaDataWriter::new(&mut bytes, metadata)
        .finish()
        .map_err(|e| invalid(e.to_string()))?;
    fs::write(path, bytes)?;
    Ok(())
}
fn refusal(result: Result<Vec<String>, Error>, reason: &str) -> Result<(), Error> {
    match result {
        Err(Error::Invalid(message)) if message.contains(reason) => Ok(()),
        other => Err(invalid(format!(
            "expected native refusal {reason:?}, got {other:?}"
        ))),
    }
}
fn rewrite_batches(
    input: &Path,
    output: &Path,
    properties: WriterProperties,
    project: bool,
) -> Result<(), Error> {
    let builder = ParquetRecordBatchReaderBuilder::try_new(fs::File::open(input)?)
        .map_err(|e| invalid(e.to_string()))?;
    let mut batches = builder
        .build()
        .map_err(|e| invalid(e.to_string()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| invalid(e.to_string()))?;
    if project {
        batches = batches
            .iter()
            .map(|b| b.project(&[0]))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| invalid(e.to_string()))?;
    }
    let first = batches.first().ok_or_else(|| invalid("batch required"))?;
    let options = ArrowWriterOptions::new()
        .with_properties(properties)
        .with_skip_arrow_metadata(true);
    let mut writer =
        ArrowWriter::try_new_with_options(fs::File::create(output)?, first.schema(), options)
            .map_err(|e| invalid(e.to_string()))?;
    for batch in batches {
        writer.write(&batch).map_err(|e| invalid(e.to_string()))?;
    }
    writer.close().map_err(|e| invalid(e.to_string()))?;
    Ok(())
}
#[test]
fn actual_footer_ranges_external_files_and_totals_are_checked() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let valid = f.0.join("valid.parquet");
    codec.write(&valid, &registry, "raw", &[VALID])?;
    let original = fs::read(&valid)?;
    let baseline = metadata(&valid)?;
    let path = f.0.join("rewritten.parquet");
    rewrite_footer(&original, &baseline, &path)?;
    assert_eq!(codec.read(&path, &registry)?, expected()?);
    for (mode, reason) in [
        "negative Parquet metadata",
        "invalid Parquet column byte range",
        "overlapping Parquet column ranges",
        "external Parquet column file",
        "page totals or offsets",
        "page totals or offsets",
        "invalid Parquet column byte range",
    ]
    .into_iter()
    .enumerate()
    {
        let mut groups = baseline.row_groups().to_vec();
        let mut columns = groups[0].columns().to_vec();
        assert!(columns.len() > 1);
        let first = &columns[0];
        let changed = match mode {
            0 => first.clone().into_builder().set_data_page_offset(-1),
            1 => first
                .clone()
                .into_builder()
                .set_total_compressed_size(64 * 1024 * 1024 + 1),
            2 => columns[1]
                .clone()
                .into_builder()
                .set_data_page_offset(first.data_page_offset()),
            3 => first
                .clone()
                .into_builder()
                .set_file_path("outside.parquet".into()),
            4 => first
                .clone()
                .into_builder()
                .set_num_values(first.num_values() + 1),
            5 => first
                .clone()
                .into_builder()
                .set_total_uncompressed_size(first.uncompressed_size() + 1),
            _ => first
                .clone()
                .into_builder()
                .set_data_page_offset(original.len() as i64),
        }
        .build()
        .map_err(|e| invalid(e.to_string()))?;
        columns[usize::from(mode == 2)] = changed;
        groups[0] = groups[0]
            .clone()
            .into_builder()
            .set_column_metadata(columns)
            .build()
            .map_err(|e| invalid(e.to_string()))?;
        let changed = baseline
            .clone()
            .into_builder()
            .set_row_groups(groups)
            .build();
        rewrite_footer(&original, &changed, &path)?;
        refusal(codec.read(&path, &registry), reason)?;
    }
    Ok(())
}
#[test]
fn independently_written_v1_v2_zstd_snappy_and_plain_files_are_admitted() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let valid = f.0.join("valid.parquet");
    codec.write(&valid, &registry, "raw", &[VALID])?;
    let meta = metadata(&valid)?;
    for version in [WriterVersion::PARQUET_1_0, WriterVersion::PARQUET_2_0] {
        for compression in [
            Compression::UNCOMPRESSED,
            Compression::ZSTD(ZstdLevel::default()),
            Compression::SNAPPY,
        ] {
            let properties = WriterProperties::builder()
                .set_writer_version(version)
                .set_compression(compression)
                .set_dictionary_enabled(false)
                .set_encoding(Encoding::PLAIN)
                .set_key_value_metadata(meta.file_metadata().key_value_metadata().cloned())
                .build();
            let path = f.0.join("independent.parquet");
            rewrite_batches(&valid, &path, properties, false)?;
            assert_eq!(
                codec.read(&path, &registry)?,
                expected()?,
                "{version:?} {compression:?}"
            );
        }
    }
    Ok(())
}
#[test]
fn actual_string_dictionary_and_delta_pages_are_refused_before_materialization() -> Result<(), Error>
{
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let valid = f.0.join("valid.parquet");
    codec.write(&valid, &registry, "raw", &[VALID])?;
    let meta = metadata(&valid)?;
    let column = meta
        .file_metadata()
        .schema_descr()
        .columns()
        .iter()
        .find(|c| c.physical_type() == Type::BYTE_ARRAY)
        .ok_or_else(|| invalid("string column required"))?
        .path()
        .clone();
    for dictionary in [false, true] {
        let properties = WriterProperties::builder()
            .set_dictionary_enabled(false)
            .set_encoding(Encoding::PLAIN)
            .set_column_dictionary_enabled(column.clone(), dictionary)
            .set_column_encoding(
                column.clone(),
                if dictionary {
                    Encoding::PLAIN
                } else {
                    Encoding::DELTA_BYTE_ARRAY
                },
            )
            .set_key_value_metadata(meta.file_metadata().key_value_metadata().cloned())
            .build();
        let path = f.0.join("encoded.parquet");
        rewrite_batches(&valid, &path, properties, false)?;
        let actual = metadata(&path)?;
        let actual_column = actual
            .row_group(0)
            .columns()
            .iter()
            .find(|c| c.column_path() == &column)
            .ok_or_else(|| invalid("column absent"))?;
        if dictionary {
            assert!(actual_column.dictionary_page_offset().is_some());
        } else {
            assert!(
                actual_column
                    .encodings()
                    .any(|e| e == Encoding::DELTA_BYTE_ARRAY)
            );
        }
        refusal(
            codec.read(&path, &registry),
            "unbounded Parquet string page encoding",
        )?;
    }
    Ok(())
}
#[test]
fn physical_schema_mismatch_is_refused_even_with_valid_native_identity() -> Result<(), Error> {
    let f = Fixture::new()?;
    let plan = compiled(&f)?;
    let codec = ParquetDataset::compile(&plan)?;
    let (_, registry) = registry(&f)?;
    let valid = f.0.join("valid.parquet");
    codec.write(&valid, &registry, "raw", &[VALID])?;
    let meta = metadata(&valid)?;
    let properties = WriterProperties::builder()
        .set_dictionary_enabled(false)
        .set_encoding(Encoding::PLAIN)
        .set_key_value_metadata(meta.file_metadata().key_value_metadata().cloned())
        .build();
    let path = f.0.join("projected.parquet");
    rewrite_batches(&valid, &path, properties, true)?;
    refusal(codec.read(&path, &registry), "physical schema differs")?;
    Ok(())
}
