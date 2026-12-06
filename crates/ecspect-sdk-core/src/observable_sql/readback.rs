//! Scoped physical-image checks. Command/read termination, UUID fencing and host
//! authority are separate requirements; a passing check is not a publication receipt.
use super::{Statement, Table, rows::InsertCommand};
use arrow_array::{Array, RecordBatch, StringArray, UInt64Array};
use arrow_schema::DataType;
use serde_json::Value;
use std::{borrow::Cow, collections::BTreeMap, error::Error, fmt, ops::Range};

const MAX_FRAME: usize = 512 * 1024;
const MAX_ROWS: usize = 500;
const MAX_IMAGE: usize = 1024 * 1024;
const MAX_TEXT: usize = 2 * 1024 * 1024;
const MAX_BATCHES: usize = 256;
const FIELDS: [&str; 10] = [
    "id",
    "tenant",
    "producer",
    "preparation",
    "definition",
    "alternative",
    "owner",
    "format",
    "members",
    "record",
];
const MEMBER_FIELDS: [&str; 6] = ["scope", "name", "kind", "equality", "ordering", "text"];

#[derive(Debug)]
#[non_exhaustive]
pub enum ReadbackError {
    Frame(&'static str),
    Shape(&'static str),
    Limit(&'static str),
    Coverage,
    Conflict,
    Encoding(serde_json::Error),
    Allocation(std::collections::TryReserveError),
}
impl fmt::Display for ReadbackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frame(s) => write!(f, "invalid readback frame: {s}"),
            Self::Shape(s) => write!(f, "invalid readback response: {s}"),
            Self::Limit(s) => write!(f, "readback exceeds {s}"),
            Self::Coverage => {
                f.write_str("readback ID population, ordering or multiplicity differs")
            }
            Self::Conflict => {
                f.write_str("readback physical row differs or has conflicting variants")
            }
            Self::Encoding(e) => write!(f, "readback JSON: {e}"),
            Self::Allocation(e) => write!(f, "readback allocation: {e}"),
        }
    }
}
impl Error for ReadbackError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Encoding(e) => Some(e),
            Self::Allocation(e) => Some(e),
            _ => None,
        }
    }
}

/// Complete row image produced by the plan's exact SELECT. Counts concern the
/// selected tenant/producer and IDs, not global table integrity or a write receipt.
pub struct ReadbackRow<'a> {
    pub id: &'a str,
    pub representative_row: &'a str,
    pub physical_copies: u64,
    pub physical_variants: u64,
}

/// Content evidence only. Extra identical copies are reported explicitly; a
/// caller requiring uniqueness must also require excess_copies() == 0.
pub struct ReadbackReport {
    range: Range<usize>,
    expected: usize,
    copies: u64,
    excess: u64,
}
impl ReadbackReport {
    pub fn row_range(&self) -> Range<usize> {
        self.range.clone()
    }
    pub fn expected_rows(&self) -> usize {
        self.expected
    }
    pub fn physical_copies(&self) -> u64 {
        self.copies
    }
    pub fn excess_copies(&self) -> u64 {
        self.excess
    }
}

pub struct ReadbackPlan {
    statement: Statement,
    expected: BTreeMap<String, (Value, u64)>,
    range: Range<usize>,
}

fn string<'a>(row: &'a Value, key: &'static str) -> Result<&'a str, ReadbackError> {
    row.get(key)
        .and_then(Value::as_str)
        .ok_or(ReadbackError::Frame(key))
}
fn image(row: &Value) -> Result<Value, ReadbackError> {
    let object = row.as_object().ok_or(ReadbackError::Frame("row object"))?;
    if object.len() != FIELDS.len() || FIELDS.iter().any(|k| !object.contains_key(*k)) {
        return Err(ReadbackError::Frame("physical fields"));
    }
    let mut values = Vec::new();
    values
        .try_reserve_exact(FIELDS.len())
        .map_err(ReadbackError::Allocation)?;
    for key in FIELDS {
        if key == "alternative" {
            let value = row[key]
                .as_i64()
                .filter(|n| *n >= 0)
                .ok_or(ReadbackError::Frame("alternative"))?;
            values.push(Value::String(value.to_string()));
        } else if key == "members" {
            let members = row[key].as_array().ok_or(ReadbackError::Frame("members"))?;
            let mut mapped = Vec::new();
            mapped
                .try_reserve_exact(members.len())
                .map_err(ReadbackError::Allocation)?;
            for member in members {
                let object = member
                    .as_object()
                    .ok_or(ReadbackError::Frame("member object"))?;
                if object.len() != MEMBER_FIELDS.len() {
                    return Err(ReadbackError::Frame("member fields"));
                }
                let mut tuple = Vec::new();
                tuple
                    .try_reserve_exact(MEMBER_FIELDS.len())
                    .map_err(ReadbackError::Allocation)?;
                for field in MEMBER_FIELDS {
                    let value = object
                        .get(field)
                        .ok_or(ReadbackError::Frame("member field"))?;
                    if !value.is_string()
                        && !(matches!(field, "ordering" | "text") && value.is_null())
                    {
                        return Err(ReadbackError::Frame("member value"));
                    }
                    tuple.push(value.clone());
                }
                mapped.push(Value::Array(tuple));
            }
            values.push(Value::Array(mapped));
        } else {
            values.push(Value::String(string(row, key)?.into()));
        }
    }
    Ok(Value::Array(values))
}

impl Table {
    /// Build a bounded SELECT from this table's private admitted frame. No I/O.
    /// The original record is an opaque String, preserving its numeric tokens.
    /// # Errors
    /// Refuses a foreign/oversized/malformed frame or inconsistent original scope.
    pub fn readback_plan(&self, frame: &InsertCommand) -> Result<ReadbackPlan, ReadbackError> {
        if frame.statement().len() > MAX_FRAME {
            return Err(ReadbackError::Limit("frame bytes"));
        }
        let range = frame.row_range();
        if range.start >= range.end || range.end > 10000 || range.len() > MAX_ROWS {
            return Err(ReadbackError::Frame("row range"));
        }
        let header = format!("INSERT INTO {} FORMAT JSONEachRow\n", self.sql());
        let body = frame
            .statement()
            .strip_prefix(&header)
            .ok_or(ReadbackError::Frame("table"))?;
        let mut expected: BTreeMap<String, (Value, u64)> = BTreeMap::new();
        let mut scope = None;
        let mut count = 0usize;
        for line in body.lines() {
            count = count.checked_add(1).ok_or(ReadbackError::Limit("rows"))?;
            if count > range.len() {
                return Err(ReadbackError::Frame("row count"));
            }
            // The only numeric physical field is the bounded association Int64.
            // Original log numbers stay inside the record String, never Value numbers.
            let row: Value = serde_json::from_str(line).map_err(ReadbackError::Encoding)?;
            let current = (
                string(&row, "tenant")?.to_owned(),
                string(&row, "producer")?.to_owned(),
            );
            if let Some(previous) = &scope {
                if previous != &current {
                    return Err(ReadbackError::Frame("scope"));
                }
            } else {
                scope = Some(current);
            }
            let id = string(&row, "id")?;
            if id.len() != 64
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return Err(ReadbackError::Frame("id"));
            }
            let value = image(&row)?;
            if let Some((prior, copies)) = expected.get_mut(id) {
                if prior != &value {
                    return Err(ReadbackError::Frame("conflicting expected ID"));
                }
                *copies = copies
                    .checked_add(1)
                    .ok_or(ReadbackError::Limit("expected copies"))?;
            } else {
                expected.insert(id.into(), (value, 1));
            }
        }
        if count != range.len() {
            return Err(ReadbackError::Frame("row count"));
        }
        let (tenant, producer) = scope.ok_or(ReadbackError::Frame("empty"))?;
        let mut parameters =
            BTreeMap::from([("tenant".into(), tenant), ("producer".into(), producer)]);
        let mut ids = Vec::new();
        ids.try_reserve_exact(expected.len())
            .map_err(ReadbackError::Allocation)?;
        for (index, id) in expected.keys().enumerate() {
            let name = format!("id{index}");
            ids.push(format!("{{{name}:String}}"));
            parameters.insert(name, id.clone());
        }
        // Both tuples are unnamed, independent of named-tuple JSON settings.
        // Alternative is a String, independent of 64-bit integer JSON settings.
        let physical = "toJSONString(tuple(id, tenant, producer, preparation, definition, toString(alternative), owner, format, arrayMap(m -> tuple(m.scope, m.name, m.kind, m.equality, m.ordering, m.text), members), record))";
        let sql = format!(
            "SELECT id, min({physical}) AS representative_row, count() AS physical_copies, uniqExact({physical}) AS physical_variants FROM {} WHERE tenant = {{tenant:String}} AND producer = {{producer:String}} AND id IN ({}) GROUP BY id ORDER BY id LIMIT {}",
            self.sql(),
            ids.join(", "),
            expected.len() + 1
        );
        let bytes = parameters
            .iter()
            .try_fold(sql.len(), |n, (k, v)| {
                n.checked_add(k.len())?.checked_add(v.len())
            })
            .ok_or(ReadbackError::Limit("query bytes"))?;
        if bytes > MAX_IMAGE {
            return Err(ReadbackError::Limit("query bytes"));
        }
        Ok(ReadbackPlan {
            statement: Statement { sql, parameters },
            expected,
            range,
        })
    }
}

impl ReadbackPlan {
    pub fn statement(&self) -> &Statement {
        &self.statement
    }

    /// Start content verification without retaining response buffers. The caller
    /// must still await successful read termination before publishing the report.
    pub fn accumulator(&self) -> ReadbackAccumulator<'_> {
        ReadbackAccumulator {
            range: self.range.clone(),
            remaining: ExpectedRows::Borrowed(self.expected.iter()),
            text_remaining: MAX_TEXT,
            batches: 0,
            copies: 0,
            excess: 0,
            poisoned: false,
        }
    }

    /// Consume the plan into a movable checker for a persistent read owner.
    /// Expected images are moved without cloning; query text/parameters are no
    /// longer retained. As with the borrowed checker, transport completion and
    /// original command confirmation remain separate requirements.
    pub fn into_accumulator(self) -> ReadbackAccumulator<'static> {
        ReadbackAccumulator {
            range: self.range,
            remaining: ExpectedRows::Owned(self.expected.into_iter()),
            text_remaining: MAX_TEXT,
            batches: 0,
            copies: 0,
            excess: 0,
            poisoned: false,
        }
    }

    /// Verify a complete response. This pure checker cannot establish transport
    /// completion, table UUID or journal/authority protection.
    /// # Errors
    /// Fails atomically on missing/conflicting rows, malformed counts or limits.
    pub fn verify_rows(&self, rows: &[ReadbackRow<'_>]) -> Result<ReadbackReport, ReadbackError> {
        let mut stream = self.accumulator();
        stream.push_rows(rows)?;
        stream.finish()
    }

    /// Verify exact Arrow schema and the complete physical-image population.
    /// # Errors
    /// Rejects absent, malformed, incomplete, conflicting or over-budget results.
    pub fn verify_arrow(&self, batches: &[RecordBatch]) -> Result<ReadbackReport, ReadbackError> {
        if batches.len() > MAX_BATCHES {
            return Err(ReadbackError::Limit("batch count"));
        }
        let mut stream = self.accumulator();
        for batch in batches {
            stream.push_arrow(batch)?;
        }
        stream.finish()
    }
}

// Sharing one comparison path avoids a borrowed/owned validation divergence.
// The owned iterator releases each consumed expected image as it advances.
enum ExpectedRows<'a> {
    Borrowed(std::collections::btree_map::Iter<'a, String, (Value, u64)>),
    Owned(std::collections::btree_map::IntoIter<String, (Value, u64)>),
}
impl<'a> ExpectedRows<'a> {
    fn len(&self) -> usize {
        match self {
            Self::Borrowed(rows) => rows.len(),
            Self::Owned(rows) => rows.len(),
        }
    }
    fn next(&mut self) -> Option<(Cow<'a, str>, Cow<'a, Value>, u64)> {
        match self {
            Self::Borrowed(rows) => rows.next().map(|(id, (value, count))| {
                (Cow::Borrowed(id.as_str()), Cow::Borrowed(value), *count)
            }),
            Self::Owned(rows) => rows
                .next()
                .map(|(id, (value, count))| (Cow::Owned(id), Cow::Owned(value), count)),
        }
    }
}

/// Incremental content comparison against a trusted immutable plan. No response
/// String, Arrow array or client budget guard is retained. Every failed push
/// permanently poisons this instance, including malformed empty batches.
///
/// This is not a transport state machine. The owner must discard it on an I/O
/// or terminal-confirmation error, and call finish only after the read succeeds.
#[must_use]
pub struct ReadbackAccumulator<'a> {
    range: Range<usize>,
    remaining: ExpectedRows<'a>,
    text_remaining: usize,
    batches: usize,
    copies: u64,
    excess: u64,
    poisoned: bool,
}
impl ReadbackAccumulator<'_> {
    fn begin(&mut self) -> Result<(), ReadbackError> {
        if self.poisoned {
            return Err(ReadbackError::Shape("prior verification failure"));
        }
        if self.batches >= MAX_BATCHES {
            return Err(ReadbackError::Limit("batch count"));
        }
        self.batches += 1;
        Ok(())
    }
    fn row(&mut self, row: &ReadbackRow<'_>) -> Result<(), ReadbackError> {
        if row.representative_row.len() > MAX_IMAGE {
            return Err(ReadbackError::Limit("row image"));
        }
        self.text_remaining = self
            .text_remaining
            .checked_sub(row.id.len())
            .and_then(|n| n.checked_sub(row.representative_row.len()))
            .ok_or(ReadbackError::Limit("response text"))?;
        let (id, expected, multiplicity) = self.remaining.next().ok_or(ReadbackError::Coverage)?;
        if row.id != id.as_ref() || row.physical_copies < multiplicity {
            return Err(ReadbackError::Coverage);
        }
        if row.physical_variants != 1 {
            return Err(ReadbackError::Conflict);
        }
        let actual: Value =
            serde_json::from_str(row.representative_row).map_err(ReadbackError::Encoding)?;
        if &actual != expected.as_ref() {
            return Err(ReadbackError::Conflict);
        }
        self.copies = self
            .copies
            .checked_add(row.physical_copies)
            .ok_or(ReadbackError::Limit("physical count"))?;
        self.excess = self
            .excess
            .checked_add(row.physical_copies - multiplicity)
            .ok_or(ReadbackError::Limit("excess count"))?;
        Ok(())
    }
    fn accept_rows(&mut self, rows: &[ReadbackRow<'_>]) -> Result<(), ReadbackError> {
        self.begin()?;
        if rows.len() > self.remaining.len() {
            return Err(ReadbackError::Coverage);
        }
        for row in rows {
            self.row(row)?;
        }
        Ok(())
    }
    /// Check one bounded batch, retaining no reference to its contents.
    /// # Errors
    /// Any error permanently invalidates the accumulator and prevents finish.
    pub fn push_rows(&mut self, rows: &[ReadbackRow<'_>]) -> Result<(), ReadbackError> {
        let result = self.accept_rows(rows);
        self.poisoned |= result.is_err();
        result
    }
    fn accept_arrow(&mut self, batch: &RecordBatch) -> Result<(), ReadbackError> {
        self.begin()?;
        let schema = batch.schema();
        let expected = [
            ("id", DataType::Utf8),
            ("representative_row", DataType::Utf8),
            ("physical_copies", DataType::UInt64),
            ("physical_variants", DataType::UInt64),
        ];
        if schema.fields().len() != expected.len()
            || schema
                .fields()
                .iter()
                .zip(expected)
                .any(|(f, (n, t))| f.name() != n || f.data_type() != &t)
        {
            return Err(ReadbackError::Shape("field name, position or type"));
        }
        if batch
            .columns()
            .iter()
            .any(|a| a.null_count() != 0 || a.len() != batch.num_rows())
        {
            return Err(ReadbackError::Shape("null or inconsistent length"));
        }
        if batch.num_rows() > self.remaining.len() {
            return Err(ReadbackError::Coverage);
        }
        let column = |i| batch.columns().get(i).ok_or(ReadbackError::Shape("column"));
        let ids = column(0)?
            .as_any()
            .downcast_ref::<StringArray>()
            .ok_or(ReadbackError::Shape("ID array"))?;
        let values = column(1)?
            .as_any()
            .downcast_ref::<StringArray>()
            .ok_or(ReadbackError::Shape("row array"))?;
        let copies = column(2)?
            .as_any()
            .downcast_ref::<UInt64Array>()
            .ok_or(ReadbackError::Shape("copies array"))?;
        let variants = column(3)?
            .as_any()
            .downcast_ref::<UInt64Array>()
            .ok_or(ReadbackError::Shape("variants array"))?;
        for i in 0..batch.num_rows() {
            self.row(&ReadbackRow {
                id: ids.value(i),
                representative_row: values.value(i),
                physical_copies: copies.value(i),
                physical_variants: variants.value(i),
            })?;
        }
        Ok(())
    }
    /// Check one Arrow batch and release all borrowed response storage on return.
    /// Empty batches count toward the same hard bound as typed-row pushes.
    /// # Errors
    /// Malformed schema/data, incorrect order or resource excess permanently fail.
    pub fn push_arrow(&mut self, batch: &RecordBatch) -> Result<(), ReadbackError> {
        let result = self.accept_arrow(batch);
        self.poisoned |= result.is_err();
        result
    }
    /// Consume the checker after the caller has confirmed read termination.
    /// The report proves content comparison only, not that external confirmation.
    /// # Errors
    /// No report escapes after a failed push, absent response or incomplete tail.
    pub fn finish(self) -> Result<ReadbackReport, ReadbackError> {
        if self.poisoned {
            return Err(ReadbackError::Shape("prior verification failure"));
        }
        if self.batches == 0 {
            return Err(ReadbackError::Shape("response absent"));
        }
        if self.remaining.len() != 0 {
            return Err(ReadbackError::Coverage);
        }
        let expected = self.range.len();
        Ok(ReadbackReport {
            range: self.range,
            expected,
            copies: self.copies,
            excess: self.excess,
        })
    }
}
