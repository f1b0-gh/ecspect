//! Decode complete observable metadata responses without coercion. The transport
//! must first confirm terminal query completion; batches alone do not prove it.
//! Arrow decoding/transport memory is bounded by the caller's execution limits.
use super::{
    Column, Properties, Table, TableError,
    definition::{Definition, TableIdentity},
};
use arrow_array::{Array, ListArray, RecordBatch, StringArray, UInt8Array};
use arrow_schema::DataType;
use std::{error::Error, fmt};

// Three fixed metadata queries need 12 rows in total. Empty batches still consume
// a slot; selected text is charged before creating the owned identity token.
const MAX_BATCHES: usize = 64;
const MAX_TEXT_BYTES: usize = 65_536;

#[derive(Debug)]
#[non_exhaustive]
pub enum ResponseError {
    Shape(&'static str),
    Limit(&'static str),
    Table(TableError),
    Allocation(std::collections::TryReserveError),
}
impl fmt::Display for ResponseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape(reason) => write!(f, "invalid observable Arrow metadata: {reason}"),
            Self::Limit(reason) => write!(f, "observable Arrow metadata exceeds {reason}"),
            Self::Table(error) => write!(f, "observable Arrow table contract: {error}"),
            Self::Allocation(error) => write!(f, "observable Arrow metadata allocation: {error}"),
        }
    }
}
impl Error for ResponseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Table(error) => Some(error),
            Self::Allocation(error) => Some(error),
            _ => None,
        }
    }
}

enum Kind {
    Text,
    Byte,
    TextList,
}
fn shape(batch: &RecordBatch, fields: &[(&str, Kind)]) -> Result<(), ResponseError> {
    let schema = batch.schema();
    if schema.fields().len() != fields.len() {
        return Err(ResponseError::Shape("field count"));
    }
    for (actual, (name, kind)) in schema.fields().iter().zip(fields) {
        let valid = match kind {
            Kind::Text => actual.data_type() == &DataType::Utf8,
            Kind::Byte => actual.data_type() == &DataType::UInt8,
            Kind::TextList => {
                matches!(actual.data_type(), DataType::List(field) if field.data_type() == &DataType::Utf8)
            }
        };
        if actual.name() != name || !valid {
            return Err(ResponseError::Shape("field name, position or type"));
        }
    }
    Ok(())
}
fn rows(batches: &[RecordBatch], expected: usize) -> Result<(), ResponseError> {
    let mut total = 0_usize;
    for batch in batches {
        total = total
            .checked_add(batch.num_rows())
            .ok_or(ResponseError::Limit("row count"))?;
        if total > expected {
            return Err(ResponseError::Shape("extra metadata rows"));
        }
    }
    if total != expected {
        return Err(ResponseError::Shape("missing metadata rows"));
    }
    Ok(())
}
fn column<T: 'static>(batch: &RecordBatch, index: usize) -> Result<&T, ResponseError> {
    batch
        .columns()
        .get(index)
        .and_then(|array| array.as_any().downcast_ref())
        .ok_or(ResponseError::Shape("array representation"))
}
fn text<'a>(
    batch: &'a RecordBatch,
    col: usize,
    row: usize,
    remaining: &mut usize,
) -> Result<&'a str, ResponseError> {
    let array: &StringArray = column(batch, col)?;
    if row >= array.len() || array.is_null(row) {
        return Err(ResponseError::Shape("null or absent text"));
    }
    let value = array.value(row);
    *remaining = remaining
        .checked_sub(value.len())
        .ok_or(ResponseError::Limit("metadata text bytes"))?;
    Ok(value)
}
fn dependencies_empty(batch: &RecordBatch, index: usize) -> Result<(), ResponseError> {
    let array: &ListArray = column(batch, index)?;
    if array.is_empty() || array.is_null(0) {
        return Err(ResponseError::Shape("null or absent dependency array"));
    }
    // Nonempty dependencies are prohibited by the table contract. Do not allocate
    // or copy their untrusted contents just to establish that they are nonempty.
    if array.value_length(0) != 0 {
        return Err(ResponseError::Table(TableError::Definition));
    }
    Ok(())
}

impl Table {
    /// Check the complete, ordered results of columns_statement,
    /// properties_statement and definition_statement. Requires Utf8 strings,
    /// UInt8 equality and List<Utf8> dependencies, with no null values. The
    /// transport must select this Arrow wire representation explicitly.
    ///
    /// The returned token identifies checked metadata, not a permission, terminal
    /// query receipt, DDL lock or guarantee of complete privilege visibility.
    /// # Errors
    /// Refuses malformed/partial/extra rows, unsupported metadata, more than 64
    /// batches across the three responses, or over 64 KiB of selected text.
    pub fn check_arrow_metadata(
        &self,
        columns: &[RecordBatch],
        properties: &[RecordBatch],
        definitions: &[RecordBatch],
    ) -> Result<TableIdentity, ResponseError> {
        let count = columns
            .len()
            .checked_add(properties.len())
            .and_then(|n| n.checked_add(definitions.len()))
            .ok_or(ResponseError::Limit("batch count"))?;
        if count > MAX_BATCHES {
            return Err(ResponseError::Limit("batch count"));
        }
        rows(columns, 10)?;
        rows(properties, 1)?;
        rows(definitions, 1)?;
        let mut remaining = MAX_TEXT_BYTES;
        let mut decoded = Vec::new();
        decoded
            .try_reserve_exact(10)
            .map_err(ResponseError::Allocation)?;
        for batch in columns {
            shape(
                batch,
                &[
                    ("name", Kind::Text),
                    ("type", Kind::Text),
                    ("default_kind", Kind::Text),
                    ("default_expression", Kind::Text),
                ],
            )?;
            for row in 0..batch.num_rows() {
                decoded.push(Column {
                    name: text(batch, 0, row, &mut remaining)?,
                    kind: text(batch, 1, row, &mut remaining)?,
                    default_kind: text(batch, 2, row, &mut remaining)?,
                    default_expression: text(batch, 3, row, &mut remaining)?,
                });
            }
        }
        self.check_columns(&decoded).map_err(ResponseError::Table)?;
        for batch in properties {
            shape(
                batch,
                &[
                    ("engine", Kind::Text),
                    ("sorting_key", Kind::Text),
                    ("primary_key", Kind::Text),
                    ("partition_key", Kind::Text),
                    ("sampling_key", Kind::Text),
                    ("engine_full", Kind::Text),
                ],
            )?;
            if batch.num_rows() == 1 {
                self.check_properties(&[Properties {
                    engine: text(batch, 0, 0, &mut remaining)?,
                    sorting_key: text(batch, 1, 0, &mut remaining)?,
                    primary_key: text(batch, 2, 0, &mut remaining)?,
                    partition_key: text(batch, 3, 0, &mut remaining)?,
                    sampling_key: text(batch, 4, 0, &mut remaining)?,
                    engine_full: text(batch, 5, 0, &mut remaining)?,
                }])
                .map_err(ResponseError::Table)?;
            }
        }
        // Validate schemas even for empty batches. No partial identity escapes if
        // a trailing empty batch has the wrong schema.
        for batch in definitions {
            shape(
                batch,
                &[
                    ("uuid", Kind::Text),
                    ("matches_expected", Kind::Byte),
                    ("dependencies_database", Kind::TextList),
                    ("dependencies_table", Kind::TextList),
                ],
            )?;
        }
        let batch = definitions
            .iter()
            .find(|b| b.num_rows() == 1)
            .ok_or(ResponseError::Shape("definition absent"))?;
        let matched: &UInt8Array = column(batch, 1)?;
        if matched.is_empty() || matched.is_null(0) || matched.value(0) > 1 {
            return Err(ResponseError::Shape("equality must be zero or one"));
        }
        dependencies_empty(batch, 2)?;
        dependencies_empty(batch, 3)?;
        self.check_definition(&[Definition {
            uuid: text(batch, 0, 0, &mut remaining)?,
            matches_expected: matched.value(0) == 1,
            dependencies_database: &[],
            dependencies_table: &[],
        }])
        .map_err(ResponseError::Table)
    }
}
