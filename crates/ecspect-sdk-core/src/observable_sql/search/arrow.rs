//! Atomic admission of a complete SQL search window. Transport completion and a
//! stable snapshot are caller obligations; Arrow batches alone establish neither.
use super::SearchWindow;
use crate::observation_history::{AdmissionRegistry, Candidate, HistoricalHit, HistoryError};
use arrow_array::{Array, RecordBatch, StringArray, UInt64Array};
use arrow_schema::DataType;
use ecspect_core::analytics::observations::{PreparationPlan, query::Lookup};
use std::{error::Error, fmt};

// Bound work before receipt I/O. The record bound matches native admission;
// total text is separate from memory already allocated by the Arrow transport.
const MAX_BATCHES: usize = 256;
const MAX_RECORD_BYTES: usize = 512 * 1024;
const MAX_TEXT_BYTES: usize = 32 * 1024 * 1024;

#[derive(Debug)]
#[non_exhaustive]
pub enum ReadError {
    Shape(&'static str),
    Limit(&'static str),
    History(HistoryError),
    Allocation(std::collections::TryReserveError),
}
impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape(reason) => write!(f, "invalid observable search response: {reason}"),
            Self::Limit(reason) => write!(f, "observable search response exceeds {reason}"),
            Self::History(error) => write!(f, "observable search admission: {error}"),
            Self::Allocation(error) => write!(f, "observable search allocation: {error}"),
        }
    }
}
impl Error for ReadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::History(error) => Some(error),
            Self::Allocation(error) => Some(error),
            _ => None,
        }
    }
}

/// Borrowed admitted hits; no result is returned if any row, including the
/// lookahead sentinel, fails admission. Counts concern matching physical rows.
pub struct Page<'a> {
    hits: Vec<HistoricalHit<'a>>,
    next_after: Option<&'a str>,
}
impl<'a> Page<'a> {
    pub fn hits(&self) -> &[HistoricalHit<'a>] {
        &self.hits
    }
    /// Last returned ID when an admitted sentinel exists. This is a keyset lower
    /// bound, not a signed cursor or a snapshot/completeness guarantee.
    pub fn next_after(&self) -> Option<&'a str> {
        self.next_after
    }
}

fn column<T: 'static>(batch: &RecordBatch, index: usize) -> Result<&T, ReadError> {
    batch
        .columns()
        .get(index)
        .and_then(|a| a.as_any().downcast_ref())
        .ok_or(ReadError::Shape("array representation"))
}
fn schema(batch: &RecordBatch) -> Result<(), ReadError> {
    let actual = batch.schema();
    let expected = [
        ("id", DataType::Utf8),
        ("representative_record", DataType::Utf8),
        ("matched_copies", DataType::UInt64),
        ("matched_variants", DataType::UInt64),
    ];
    if actual.fields().len() != expected.len() {
        return Err(ReadError::Shape("field count"));
    }
    for (field, (name, kind)) in actual.fields().iter().zip(expected) {
        if field.name() != name || field.data_type() != &kind {
            return Err(ReadError::Shape("field name, position or type"));
        }
    }
    if batch
        .columns()
        .iter()
        .any(|a| a.null_count() != 0 || a.len() != batch.num_rows())
    {
        return Err(ReadError::Shape("null or inconsistent column length"));
    }
    Ok(())
}

impl SearchWindow {
    /// Admit one terminally confirmed window using trusted local receipts and
    /// original-value query checks. Transport must select Utf8/UInt64 columns in
    /// the exact search_statement order. For an empty result, supply one empty
    /// batch carrying the confirmed schema rather than an absent response.
    ///
    /// The host retains the query scope, table identity and snapshot across
    /// pages and protects the admission registry. This method cannot establish
    /// omitted-row completeness or exclude concurrent writes, DDL or retention.
    /// # Errors
    /// Refuses malformed/unsorted/duplicate/out-of-window rows, missing receipts,
    /// conflicting variants, changed bytes or predicates, and resource excess.
    /// Checks the sentinel too; no partial page escapes on any error.
    pub fn admit_arrow<'a>(
        &self,
        plan: &PreparationPlan<'_>,
        lookup: &Lookup<'_, '_>,
        registry: &AdmissionRegistry,
        batches: &'a [RecordBatch],
    ) -> Result<Page<'a>, ReadError> {
        if batches.is_empty() {
            return Err(ReadError::Shape("response schema absent"));
        }
        if batches.len() > MAX_BATCHES {
            return Err(ReadError::Limit("batch count"));
        }
        let mut count = 0_usize;
        for batch in batches {
            schema(batch)?;
            count = count
                .checked_add(batch.num_rows())
                .ok_or(ReadError::Limit("row count"))?;
            if count > self.limit + 1 {
                return Err(ReadError::Limit("window rows including sentinel"));
            }
        }
        let mut candidates = Vec::new();
        candidates
            .try_reserve_exact(count)
            .map_err(ReadError::Allocation)?;
        let mut remaining = MAX_TEXT_BYTES;
        let mut previous = self.after.as_deref();
        for batch in batches {
            let ids: &StringArray = column(batch, 0)?;
            let records: &StringArray = column(batch, 1)?;
            let copies: &UInt64Array = column(batch, 2)?;
            let variants: &UInt64Array = column(batch, 3)?;
            for row in 0..batch.num_rows() {
                // RecordBatch lengths and nulls were checked before any value access.
                let id = ids.value(row);
                let record = records.value(row).as_bytes();
                if id.len() != 64
                    || !id
                        .bytes()
                        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                {
                    return Err(ReadError::Shape("lowercase SHA256 identity required"));
                }
                if previous.is_some_and(|prior| id <= prior) {
                    return Err(ReadError::Shape(
                        "strict ascending IDs after the window bound required",
                    ));
                }
                previous = Some(id);
                if record.len() > MAX_RECORD_BYTES {
                    return Err(ReadError::Limit("record bytes"));
                }
                remaining = remaining
                    .checked_sub(id.len())
                    .and_then(|n| n.checked_sub(record.len()))
                    .ok_or(ReadError::Limit("total text bytes"))?;
                candidates.push(Candidate {
                    id,
                    record,
                    matched_copies: copies.value(row),
                    matched_variants: variants.value(row),
                });
            }
        }
        let has_more = candidates.len() > self.limit;
        let mut hits = Vec::new();
        hits.try_reserve_exact(candidates.len().min(self.limit))
            .map_err(ReadError::Allocation)?;
        for candidate in candidates {
            let hit = registry
                .verify(plan, lookup, candidate)
                .map_err(ReadError::History)?;
            if hits.len() < self.limit {
                hits.push(hit);
            }
        }
        let next_after = if has_more {
            hits.last().map(HistoricalHit::id)
        } else {
            None
        };
        Ok(Page { hits, next_after })
    }
}
