//! Native typed Parquet files in a host-owned immutable local namespace.
//! File installation is not an Iceberg transaction or a durable event receipt.
pub mod arrow_schema;
pub mod arrow_values;
pub mod clustering;
pub mod dictionary_nodes;
pub mod field_ids;
pub mod layout;
pub mod local_files;
pub mod numbers;
pub mod parquet_preflight;
pub mod physical_rows;
pub mod records;
pub mod rows;
mod statistics;
use self::{
    arrow_schema::{ArrowPlan, LAYOUT_REVISION},
    clustering::{BatchOrder, ClusterPlan},
    local_files::{BatchStage, LocalFiles},
    physical_rows::PhysicalRows,
    records::{BatchLimits, RecordCodec},
};
use crate::{Error, dataset::DatasetPlan, descriptor_store::DescriptorRegistry};
use ecspect_core::analytics::selection::FieldSelection;
use parquet::{
    arrow::{
        ArrowSchemaConverter, ArrowWriter,
        arrow_reader::{ArrowReaderMetadata, ArrowReaderOptions, ParquetRecordBatchReaderBuilder},
        arrow_writer::ArrowWriterOptions,
    },
    basic::{Compression, Encoding, Type, ZstdLevel},
    file::{
        metadata::{KeyValue, ParquetMetaData, ParquetMetaDataReader},
        properties::WriterProperties,
    },
};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::Arc,
};

const MAX_EXPANDED: u64 = 256 * 1024 * 1024;
const MAX_COLUMN: u64 = 64 * 1024 * 1024;
const MAX_PAGE_HEADER: usize = 64 * 1024;
const MAX_PAGES: usize = 65536;
const DESCRIPTOR: &str = "ecspect.native.descriptor";
const SELECTION: &str = "ecspect.native.selection";
const LAYOUT: &str = "ecspect.native.layout";
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
fn parquet_error(error: parquet::errors::ParquetError) -> Error {
    invalid(format!("native Parquet: {error}"))
}
fn unsigned(value: i64) -> Result<u64, Error> {
    u64::try_from(value).map_err(|_| invalid("negative Parquet metadata count/offset"))
}
fn add(total: &mut u64, value: u64, limit: u64) -> Result<(), Error> {
    *total = total
        .checked_add(value)
        .ok_or_else(|| invalid("Parquet budget overflow"))?;
    if *total > limit {
        return Err(invalid("Parquet aggregate resource limit exceeded"));
    }
    Ok(())
}
fn storage(path: &Path) -> Result<(LocalFiles, String), Error> {
    let path = std::path::absolute(path)?;
    let parent = path
        .parent()
        .ok_or_else(|| invalid("Parquet file parent required"))?;
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .ok_or_else(|| invalid("Parquet UTF8 filename required"))?;
    Ok((
        LocalFiles::open(parent, LocalFiles::MAX_BYTES)?,
        name.to_owned(),
    ))
}

pub struct ParquetDataset<'a> {
    records: RecordCodec<'a>,
    arrow: ArrowPlan,
    limits: BatchLimits,
    table_bound: bool,
}
impl<'a> ParquetDataset<'a> {
    /// Bind to IDs from an authoritative published table; allocation stays with Iceberg.
    pub fn compile_with_table_schema(
        plan: &'a DatasetPlan,
        table: &::arrow_schema::Schema,
    ) -> Result<Self, Error> {
        let mut codec = Self::compile(plan)?;
        codec.arrow.schema = field_ids::bind(&codec.arrow.schema, table)?;
        codec.table_bound = true;
        Ok(codec)
    }

    pub fn compile(plan: &'a DatasetPlan) -> Result<Self, Error> {
        let limits = BatchLimits::default();
        let records = RecordCodec::compile(plan, limits)?;
        Self::from_records(records, limits)
    }
    /// Store a lossless subset with the full dataset descriptor and validation.
    pub fn compile_selected(
        plan: &'a DatasetPlan,
        selection: &FieldSelection,
    ) -> Result<Self, Error> {
        let limits = BatchLimits::default();
        let records = RecordCodec::compile_selected(plan, selection, limits)?;
        Self::from_records(records, limits)
    }
    fn from_records(records: RecordCodec<'a>, limits: BatchLimits) -> Result<Self, Error> {
        let arrow = ArrowPlan::compile(records.layout())?;
        Ok(Self {
            records,
            arrow,
            limits,
            table_bound: false,
        })
    }
    fn physical_rows(&self) -> Result<PhysicalRows<'_>, Error> {
        if self.table_bound {
            PhysicalRows::with_table_schema(
                self.records.layout(),
                self.limits.row,
                &self.arrow.schema,
            )
        } else {
            PhysicalRows::new(self.records.layout(), self.limits.row)
        }
    }
    /// Check one document against the complete dataset and physical projection.
    /// This performs no registry publication or file I/O and retains no row.
    pub fn validate_document(&self, selection: &str, document: &[u8]) -> Result<(), Error> {
        self.records.prepare(selection, &[document]).map(|_| ())
    }
    pub fn write(
        &self,
        path: &Path,
        registry: &DescriptorRegistry,
        selection: &str,
        documents: &[&[u8]],
    ) -> Result<(), Error> {
        let batch = self.encode(selection, documents)?;
        let (files, name) = storage(path)?;
        registry.publish(self.records.descriptor())?;
        self.write_part(&files, &name, selection, &batch)
    }

    /// Install one nonempty append in an immutable host-owned local directory.
    /// The caller supplies one stable destination per append and a single source/tenant.
    /// Files become visible together via Linux no-replace rename. On an uncertain
    /// result, repeat with the same destination, input, and writer version. Identical
    /// files are confirmed and conflicting contents are refused. A descriptor can
    /// survive a failed installation. A process killed before rename can leave a
    /// private `.ecspect-parquet-batch-*` sibling for host cleanup after the writer
    /// exits. Publish the returned paths to Iceberg in a separate host transaction.
    pub fn write_batch(
        &self,
        directory: &Path,
        registry: &DescriptorRegistry,
        selection: &str,
        documents: &[&[u8]],
        order: BatchOrder<'_>,
    ) -> Result<Vec<PathBuf>, Error> {
        if documents.is_empty() {
            return Err(invalid("empty native Parquet append"));
        }
        let plan = match order {
            BatchOrder::Arrival { rows_per_file } => {
                ClusterPlan::arrival(documents.len(), rows_per_file)?
            }
            BatchOrder::EventTime {
                policy,
                event_micros,
            } => {
                if documents.len() != event_micros.len() {
                    return Err(invalid("clustering requires one event time per document"));
                }
                policy.plan(event_micros)?
            }
        };
        let (parent, name) = storage(directory)?;
        let stage = BatchStage::new(&parent, &name)?;
        let mut parts = Vec::with_capacity(plan.files().len());
        for (index, ordinals) in plan.files().enumerate() {
            let docs = ordinals.iter().map(|&i| documents[i]).collect::<Vec<_>>();
            let batch = self.encode(selection, &docs)?;
            let part = format!("part-{index:04}.parquet");
            self.write_part(stage.files(), &part, selection, &batch)?;
            parts.push(part);
        }
        registry.publish(self.records.descriptor())?;
        stage.install(&parts)?;
        Ok(parts.into_iter().map(|part| directory.join(part)).collect())
    }

    fn encode(
        &self,
        selection: &str,
        documents: &[&[u8]],
    ) -> Result<arrow_array::RecordBatch, Error> {
        let prepared = self.records.prepare(selection, documents)?;
        self.physical_rows()?
            .encode(prepared.cells(), arrow_values::Limits::default())
    }

    fn write_part(
        &self,
        files: &LocalFiles,
        name: &str,
        selection: &str,
        batch: &arrow_array::RecordBatch,
    ) -> Result<(), Error> {
        let descriptor = self.records.descriptor();
        let properties = statistics::configure(WriterProperties::builder(), batch)
            .set_compression(Compression::ZSTD(ZstdLevel::default()))
            .set_dictionary_enabled(false)
            .set_encoding(Encoding::PLAIN)
            .set_max_row_group_row_count(Some(self.limits.max_rows))
            .set_key_value_metadata(Some(vec![
                KeyValue::new(DESCRIPTOR.into(), descriptor.fingerprint().to_owned()),
                KeyValue::new(SELECTION.into(), selection.to_owned()),
                KeyValue::new(LAYOUT.into(), LAYOUT_REVISION.to_owned()),
            ]))
            .build();
        let options = ArrowWriterOptions::new()
            .with_properties(properties)
            .with_skip_arrow_metadata(true);
        files.publish(name, |file| {
            let mut writer = ArrowWriter::try_new_with_options(file, batch.schema(), options)
                .map_err(parquet_error)?;
            writer.write(batch).map_err(parquet_error)?;
            writer.close().map_err(parquet_error)?;
            Ok(())
        })?;
        Ok(())
    }
    pub fn read(&self, path: &Path, registry: &DescriptorRegistry) -> Result<Vec<String>, Error> {
        let (files, name) = storage(path)?;
        let mut file = files.read(&name)?;
        let (footer_start, guard) = check_footer(&mut file)?;
        let metadata = ParquetMetaDataReader::new()
            .parse_and_finish(&file)
            .map_err(parquet_error)?;
        let information = metadata.file_metadata();
        if unsigned(information.num_rows())? != guard.rows as u64
            || metadata.row_groups().len() != guard.row_groups
        {
            return Err(invalid("Parquet footer counts disagree"));
        }
        let expected = ArrowSchemaConverter::new()
            .convert(&self.arrow.schema)
            .map_err(parquet_error)?;
        if information.schema_descr().root_schema().get_fields()
            != expected.root_schema().get_fields()
        {
            return Err(invalid(
                "Parquet physical schema differs from admitted layout",
            ));
        }
        let mut keys = BTreeMap::new();
        for entry in information.key_value_metadata().into_iter().flatten() {
            if keys
                .insert(entry.key.as_str(), entry.value.as_deref())
                .is_some()
            {
                return Err(invalid("duplicate Parquet metadata key"));
            }
        }
        if keys.contains_key("ARROW:schema") {
            return Err(invalid(
                "native Parquet must reference the admitted schema, not embed Arrow schema",
            ));
        }
        let required = |name| {
            keys.get(name)
                .copied()
                .flatten()
                .ok_or_else(|| invalid("missing native Parquet identity"))
        };
        let reference = required(DESCRIPTOR)?.to_owned();
        let selection = required(SELECTION)?.to_owned();
        if required(LAYOUT)? != LAYOUT_REVISION {
            return Err(invalid("unknown native Parquet layout"));
        }
        registry.read(&reference, self.records.descriptor())?;
        self.records.prepare(&selection, &[])?;
        check_columns(&mut file, &metadata, footer_start)?;
        let options = ArrowReaderOptions::new()
            .with_skip_arrow_metadata(true)
            .with_schema(Arc::new(self.arrow.schema.clone()));
        let metadata =
            ArrowReaderMetadata::try_new(Arc::new(metadata), options).map_err(parquet_error)?;
        let reader = ParquetRecordBatchReaderBuilder::new_with_metadata(file, metadata)
            .with_batch_size(self.limits.max_rows)
            .build()
            .map_err(parquet_error)?;
        let codec = self.physical_rows()?;
        let mut cells = Vec::new();
        for batch in reader {
            let mut batch =
                batch.map_err(|error| invalid(format!("native Parquet Arrow batch: {error}")))?;
            // Parquet strips top-level Arrow metadata from materialized batches.
            // Restore only the trusted plan metadata; field checks remain exact.
            batch
                .schema_metadata_mut()
                .extend(self.arrow.schema.metadata().clone());
            if batch.num_rows() > self.limits.max_rows.saturating_sub(cells.len()) {
                return Err(invalid("decoded Parquet row count exceeds bound"));
            }
            cells.extend(codec.decode(&batch, arrow_values::Limits::default())?);
        }
        if cells.len() != guard.rows {
            return Err(invalid("decoded Parquet row count disagrees with footer"));
        }
        self.records
            .restore(registry, &reference, &selection, &cells)
    }
}

fn check_footer(file: &mut File) -> Result<(u64, parquet_preflight::Footer), Error> {
    let length = file.metadata()?.len();
    if length < 12 {
        return Err(invalid("truncated Parquet file"));
    }
    file.seek(SeekFrom::Start(0))?;
    let mut magic = [0; 4];
    file.read_exact(&mut magic)?;
    if &magic != b"PAR1" {
        return Err(invalid("invalid Parquet magic"));
    }
    file.seek(SeekFrom::End(-8))?;
    let mut tail = [0; 8];
    file.read_exact(&mut tail)?;
    if &tail[4..] != b"PAR1" {
        return Err(invalid("invalid Parquet trailer"));
    }
    let size = u32::from_le_bytes([tail[0], tail[1], tail[2], tail[3]]) as usize;
    let limits = parquet_preflight::Limits::default();
    if size == 0 || size > limits.max_bytes || size as u64 > length - 12 {
        return Err(invalid("Parquet footer length exceeds bound"));
    }
    let start = length - 8 - size as u64;
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = vec![0; size];
    file.read_exact(&mut bytes)?;
    Ok((start, parquet_preflight::footer(&bytes, limits)?))
}

fn check_columns(
    file: &mut File,
    metadata: &ParquetMetaData,
    footer_start: u64,
) -> Result<(), Error> {
    let mut rows = 0;
    let mut compressed = 0;
    let mut ranges = Vec::new();
    for group in metadata.row_groups() {
        let count = unsigned(group.num_rows())?;
        if count == 0 {
            return Err(invalid("empty Parquet row group"));
        }
        add(&mut rows, count, 4096)?;
        for column in group.columns() {
            if ranges.len() >= 262144 {
                return Err(invalid("Parquet column-chunk limit exceeded"));
            }
            if column.file_path().is_some() {
                return Err(invalid("external Parquet column file is not admitted"));
            }
            if !matches!(
                column.compression(),
                Compression::UNCOMPRESSED | Compression::ZSTD(_) | Compression::SNAPPY
            ) {
                return Err(invalid("unsupported native Parquet compression"));
            }
            let start = unsigned(
                column
                    .dictionary_page_offset()
                    .unwrap_or(column.data_page_offset()),
            )?;
            let data = unsigned(column.data_page_offset())?;
            let size = unsigned(column.compressed_size())?;
            let end = start
                .checked_add(size)
                .ok_or_else(|| invalid("Parquet column range overflow"))?;
            if start < 4
                || size == 0
                || size > MAX_COLUMN
                || end > footer_start
                || data < start
                || data >= end
            {
                return Err(invalid("invalid Parquet column byte range"));
            }
            add(&mut compressed, size, LocalFiles::MAX_BYTES)?;
            ranges.push((start, end, column));
        }
    }
    if rows != unsigned(metadata.file_metadata().num_rows())? {
        return Err(invalid("Parquet row-group totals disagree"));
    }
    ranges.sort_by_key(|(start, _, _)| *start);
    let mut previous = 4;
    for (start, end, _) in &ranges {
        if *start < previous {
            return Err(invalid("overlapping Parquet column ranges"));
        }
        previous = *end;
    }
    let (mut total_values, mut expanded, mut pages) = (0, 0, 0usize);
    for (start, end, column) in ranges {
        let size =
            usize::try_from(end - start).map_err(|_| invalid("Parquet chunk length overflow"))?;
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = vec![0; size];
        file.read_exact(&mut bytes)?;
        let (mut offset, mut data_values, mut uncompressed, mut first_data) =
            (0usize, 0u64, 0u64, None);
        while offset < bytes.len() {
            if pages >= MAX_PAGES {
                return Err(invalid("Parquet page count exceeded"));
            }
            pages += 1;
            let header = parquet_preflight::page(
                &bytes[offset..bytes.len().min(offset + MAX_PAGE_HEADER)],
                parquet_preflight::Limits::default(),
            )?;
            if column.column_type() == Type::BYTE_ARRAY
                && (header.kind == 2 || (header.kind != 1 && header.encoding != Some(0)))
            {
                return Err(invalid("unbounded Parquet string page encoding"));
            }
            if header.kind != 1 && !matches!(header.encoding, Some(0 | 2 | 3 | 8)) {
                return Err(invalid("unsupported native Parquet page encoding"));
            }
            if header.kind == 0 || header.kind == 3 {
                first_data.get_or_insert(start + offset as u64);
                add(&mut data_values, header.values as u64, 1_048_576)?;
            }
            add(&mut total_values, header.values as u64, 1_048_576)?;
            let expanded_page = (header.header_bytes as u64)
                .checked_add(header.uncompressed_bytes as u64)
                .ok_or_else(|| invalid("Parquet expanded page overflow"))?;
            add(&mut uncompressed, expanded_page, MAX_EXPANDED)?;
            add(&mut expanded, expanded_page, MAX_EXPANDED)?;
            add(&mut expanded, (header.values as u64) * 16, MAX_EXPANDED)?;
            offset = offset
                .checked_add(header.header_bytes)
                .and_then(|v| v.checked_add(header.compressed_bytes))
                .ok_or_else(|| invalid("Parquet page range overflow"))?;
            if offset > bytes.len() {
                return Err(invalid("Parquet page exceeds column range"));
            }
        }
        if data_values != unsigned(column.num_values())?
            || uncompressed != unsigned(column.uncompressed_size())?
            || first_data != Some(unsigned(column.data_page_offset())?)
        {
            return Err(invalid(
                "Parquet page totals or offsets disagree with column metadata",
            ));
        }
    }
    Ok(())
}
