//! Atomic, bounded JSONEachRow framing of trusted native preparation outputs.
//! The original JSON is an intact String, never parsed through a float bridge.
use super::Table;
use ecspect_core::{
    analytics::observations::{
        PreparedObservation, PreparedObservations,
        typed::MemberScope,
        values::{ValueError, ValuePlan},
    },
    observables::extract::ExtractedAtom,
    raw_document::{RawDocument, RawNode},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    error::Error,
    fmt,
    io::{self, Write},
    ops::Range,
};

const MAX_COMMAND: usize = 512 * 1024;
const MAX_TOTAL: usize = 32 * 1024 * 1024;
const MAX_ROWS: usize = 500;

/// Independent output limits; these are not aggregate RSS bounds. Record parsing,
/// typed keys and one JSON value tree are temporary working allocations.
#[derive(Debug, Clone, Copy)]
pub struct FrameLimits {
    pub command_bytes: usize,
    pub total_bytes: usize,
    pub rows_per_command: usize,
}
impl Default for FrameLimits {
    fn default() -> Self {
        Self {
            command_bytes: MAX_COMMAND,
            total_bytes: MAX_TOTAL,
            rows_per_command: MAX_ROWS,
        }
    }
}
impl FrameLimits {
    fn check(self) -> Result<(), FrameError> {
        if self.command_bytes == 0
            || self.command_bytes > MAX_COMMAND
            || self.total_bytes == 0
            || self.total_bytes > MAX_TOTAL
            || self.rows_per_command == 0
            || self.rows_per_command > MAX_ROWS
        {
            return Err(FrameError::Invalid("framing limits outside hard bounds"));
        }
        Ok(())
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum FrameError {
    Invalid(&'static str),
    Limit(&'static str),
    Document(ecspect_core::Error),
    Value(ValueError),
    Encoding(serde_json::Error),
    Utf8(std::str::Utf8Error),
    Allocation(std::collections::TryReserveError),
}
impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(reason) => write!(f, "invalid observation framing: {reason}"),
            Self::Limit(reason) => write!(f, "observation framing exceeds {reason}"),
            Self::Document(e) => write!(f, "observation document: {e}"),
            Self::Value(e) => write!(f, "observation comparison: {e}"),
            Self::Encoding(e) => write!(f, "observation encoding: {e}"),
            Self::Utf8(e) => write!(f, "observation UTF8: {e}"),
            Self::Allocation(e) => write!(f, "observation allocation: {e}"),
        }
    }
}
impl Error for FrameError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Document(e) => Some(e),
            Self::Value(e) => Some(e),
            Self::Encoding(e) => Some(e),
            Self::Utf8(e) => Some(e),
            Self::Allocation(e) => Some(e),
            _ => None,
        }
    }
}

/// A complete command and its half-open range in the original prepared batch.
/// Possession does not authorize dispatch, retries or publication confirmation.
#[derive(Debug)]
pub struct InsertCommand {
    rows: Range<usize>,
    statement: String,
}
impl InsertCommand {
    pub fn row_range(&self) -> Range<usize> {
        self.rows.clone()
    }
    pub fn statement(&self) -> &str {
        &self.statement
    }
}

fn field<'a>(node: RawNode<'a>, name: &str) -> Result<&'a str, FrameError> {
    node.get(name)
        .and_then(RawNode::string)
        .ok_or(FrameError::Invalid("prepared record string absent"))
}

fn row(
    table: &Table,
    batch: &PreparedObservations,
    record: &PreparedObservation,
    plans: &mut BTreeMap<String, ValuePlan>,
) -> Result<Value, FrameError> {
    let doc = RawDocument::parse(record.bytes()).map_err(FrameError::Document)?;
    let root = doc.root();
    if field(root, "format")? != "ecspect-native-observation-v2"
        || field(root, "preparation_sha256")? != batch.plan_fingerprint()
    {
        return Err(FrameError::Invalid(
            "unsupported or foreign prepared record",
        ));
    }
    let source = root
        .get("source")
        .ok_or(FrameError::Invalid("record source absent"))?;
    let occurrence = root
        .get("occurrence")
        .ok_or(FrameError::Invalid("record occurrence absent"))?;
    let mut members = Vec::new();
    // Each native field's atoms keep their order, including repeated values and
    // repeated paths. Never search globally for a matching value or merge owners.
    let mut offsets = BTreeMap::new();
    for member in record.members() {
        let scope = match member.scope() {
            MemberScope::Component => "component",
            MemberScope::Context => "context",
        };
        let collection = if scope == "component" {
            "components"
        } else {
            "context"
        };
        let index = offsets.entry((scope, member.name())).or_insert(0usize);
        let atom = occurrence
            .get(collection)
            .and_then(|n| n.get(member.name()))
            .and_then(|n| n.at(*index))
            .ok_or(FrameError::Invalid("prepared member atom absent"))?;
        if field(atom, "path")? != member.path() {
            return Err(FrameError::Invalid("prepared member path differs"));
        }
        *index = index
            .checked_add(1)
            .ok_or(FrameError::Limit("member count"))?;
        let value = atom
            .get("value")
            .ok_or(FrameError::Invalid("prepared member value absent"))?;
        if !plans.contains_key(member.kind()) {
            plans.insert(
                member.kind().into(),
                ValuePlan::new(member.kind()).map_err(FrameError::Value)?,
            );
        }
        let plan = plans
            .get(member.kind())
            .ok_or(FrameError::Invalid("value plan absent"))?;
        let atom = ExtractedAtom::Original(value);
        let checked = plan.check(&atom).map_err(FrameError::Value)?;
        if checked.comparison_key().map_err(FrameError::Value)? != member.key().as_bytes() {
            return Err(FrameError::Invalid("prepared member equality differs"));
        }
        let ordering = checked.order_key().map_err(FrameError::Value)?;
        let text = if matches!(member.kind(), "keyword" | "wildcard") {
            value.string()
        } else {
            None
        };
        members.push(
            json!({"scope":scope,"name":member.name(),"kind":member.kind(),
            "equality":member.key(),"ordering":ordering,"text":text}),
        );
    }
    let alternative = i64::try_from(record.alternative())
        .map_err(|_| FrameError::Limit("signed association index"))?;
    Ok(
        json!({"id":record.id(),"tenant":field(source,"tenant")?,"producer":field(source,"producer")?,
        "preparation":batch.plan_fingerprint(),"definition":record.definition(),"alternative":alternative,
        "owner":record.owner(),"format":table.format(),"members":members,
        "record":std::str::from_utf8(record.bytes()).map_err(FrameError::Utf8)?}),
    )
}

struct Limited {
    bytes: Vec<u8>,
    cap: usize,
    failure: Option<FrameError>,
}
impl Write for Limited {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let error = if self
            .bytes
            .len()
            .checked_add(bytes.len())
            .is_none_or(|size| size > self.cap)
        {
            Some(FrameError::Limit("command bytes"))
        } else {
            self.bytes
                .try_reserve(bytes.len())
                .err()
                .map(FrameError::Allocation)
        };
        if let Some(error) = error {
            self.failure = Some(error);
            return Err(io::Error::other("bounded frame refused"));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Table {
    /// Prepare every JSONEachRow command before exposing any of them. Values are
    /// encoded as JSON data, never interpolated as SQL literals. Headers, newline
    /// framing and JSON escaping count toward every command and total byte cap.
    ///
    /// # Errors
    /// Refuses invalid limits, any oversized row/total, unsupported prepared
    /// encoding or comparison failure atomically. No I/O or partial output.
    pub fn insert_commands(
        &self,
        batch: &PreparedObservations,
        limits: FrameLimits,
    ) -> Result<Vec<InsertCommand>, FrameError> {
        limits.check()?;
        if batch.records().is_empty() {
            return Ok(Vec::new());
        }
        let header = format!("INSERT INTO {} FORMAT JSONEachRow\n", self.sql());
        let row_cap = limits
            .command_bytes
            .checked_sub(header.len() + 1)
            .ok_or(FrameError::Limit("command header"))?;
        let mut plans = BTreeMap::new();
        let mut result = Vec::new();
        let mut start = 0usize;
        let mut body = header.clone();
        let mut completed_bytes = 0usize;
        for (index, record) in batch.records().iter().enumerate() {
            let value = row(self, batch, record, &mut plans)?;
            let mut output = Limited {
                bytes: Vec::new(),
                cap: row_cap,
                failure: None,
            };
            if let Err(cause) = serde_json::to_writer(&mut output, &value) {
                return Err(output.failure.unwrap_or(FrameError::Encoding(cause)));
            }
            let line = std::str::from_utf8(&output.bytes).map_err(FrameError::Utf8)?;
            let next = body
                .len()
                .checked_add(line.len() + 1)
                .ok_or(FrameError::Limit("command bytes"))?;
            if index > start
                && (index - start >= limits.rows_per_command || next > limits.command_bytes)
            {
                completed_bytes = completed_bytes
                    .checked_add(body.len())
                    .ok_or(FrameError::Limit("total bytes"))?;
                result.push(InsertCommand {
                    rows: start..index,
                    statement: body,
                });
                body = header.clone();
                start = index;
            }
            let pending = body
                .len()
                .checked_add(line.len() + 1)
                .ok_or(FrameError::Limit("command bytes"))?;
            if completed_bytes
                .checked_add(pending)
                .is_none_or(|n| n > limits.total_bytes)
            {
                return Err(FrameError::Limit("total bytes"));
            }
            body.try_reserve(line.len() + 1)
                .map_err(FrameError::Allocation)?;
            body.push_str(line);
            body.push('\n');
        }
        result.push(InsertCommand {
            rows: start..batch.records().len(),
            statement: body,
        });
        Ok(result)
    }
}
