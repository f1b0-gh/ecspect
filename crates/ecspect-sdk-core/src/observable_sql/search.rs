//! Parameterized windows over exact indexes. No transport or historical admission.
use super::{Statement, Table};
use ecspect_core::analytics::observations::{
    query::{
        Lookup, QueryError,
        index::{IndexedLookup, IndexedOperation},
    },
    typed::MemberScope,
};
use std::{collections::BTreeMap, error::Error, fmt};

const MAX_BYTES: usize = 1024 * 1024;
#[derive(Debug)]
#[non_exhaustive]
pub enum SearchError {
    Invalid(&'static str),
    Limit(&'static str),
    Query(QueryError),
    Allocation(std::collections::TryReserveError),
}
impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(reason) => write!(f, "invalid observable SQL query: {reason}"),
            Self::Limit(reason) => write!(f, "observable SQL query exceeds {reason}"),
            Self::Query(error) => write!(f, "observable index plan: {error}"),
            Self::Allocation(error) => write!(f, "observable query allocation: {error}"),
        }
    }
}
impl Error for SearchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Query(e) => Some(e),
            Self::Allocation(e) => Some(e),
            _ => None,
        }
    }
}

/// Explicit keyset lower bound. It is not an authenticated cursor, snapshot or
/// ingestion completeness guarantee. The caller retains the same query scope.
pub struct SearchWindow {
    limit: usize,
    after: Option<String>,
    bytes: usize,
}
impl SearchWindow {
    /// # Errors
    /// Requires 1..1000 logical IDs and an optional lowercase 64-hex after-id.
    pub fn new(limit: usize, after: Option<&str>) -> Result<Self, SearchError> {
        if !(1..=1000).contains(&limit) {
            return Err(SearchError::Invalid("1..1000 IDs required"));
        }
        if after.is_some_and(|s| {
            s.len() != 64
                || !s
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        }) {
            return Err(SearchError::Invalid("lowercase SHA256 after-id required"));
        }
        Ok(Self {
            limit,
            after: after.map(str::to_owned),
            bytes: MAX_BYTES,
        })
    }
    /// Lower the cap on SQL plus parameter-name/value UTF8 bytes. HTTP encoding,
    /// temporary index plans and allocator overhead are separate resources.
    /// # Errors
    /// Refuses zero or more than the 1 MiB hard cap.
    pub fn with_byte_limit(mut self, bytes: usize) -> Result<Self, SearchError> {
        if bytes == 0 || bytes > MAX_BYTES {
            return Err(SearchError::Invalid("query byte limit"));
        }
        self.bytes = bytes;
        Ok(self)
    }
}

struct Compiler<'a> {
    sql: String,
    parameters: BTreeMap<String, String>,
    names: BTreeMap<&'a str, String>,
    remaining: usize,
}
impl<'a> Compiler<'a> {
    fn charge(&mut self, bytes: usize) -> Result<(), SearchError> {
        self.remaining = self
            .remaining
            .checked_sub(bytes)
            .ok_or(SearchError::Limit("SQL and parameter bytes"))?;
        Ok(())
    }
    fn push(&mut self, text: &str) -> Result<(), SearchError> {
        self.charge(text.len())?;
        self.sql
            .try_reserve(text.len())
            .map_err(SearchError::Allocation)?;
        self.sql.push_str(text);
        Ok(())
    }
    fn bind(&mut self, value: &'a str) -> Result<String, SearchError> {
        if let Some(name) = self.names.get(value) {
            return Ok(format!("{{{name}:String}}"));
        }
        let name = format!("p{}", self.parameters.len());
        self.charge(name.len() + value.len())?;
        self.parameters.insert(name.clone(), value.into());
        self.names.insert(value, name.clone());
        Ok(format!("{{{name}:String}}"))
    }
    fn comparison(&mut self, operator: &str, key: &'a str) -> Result<(), SearchError> {
        let bound = self.bind(key)?;
        self.push(&format!("ifNull(m.ordering {operator} {bound}, 0)"))
    }
    fn filters(&mut self, plan: &'a IndexedLookup) -> Result<(), SearchError> {
        let mut groups: BTreeMap<Vec<&'static str>, Vec<usize>> = BTreeMap::new();
        for (&index, kinds) in plan.alternatives() {
            groups.entry(kinds.clone()).or_default().push(index);
        }
        self.push("(")?;
        for (group, (kinds, alternatives)) in groups.iter().enumerate() {
            if group > 0 {
                self.push(" OR ")?;
            }
            self.push("(alternative IN (")?;
            for (i, alternative) in alternatives.iter().enumerate() {
                if i > 0 {
                    self.push(", ")?;
                }
                let signed = i64::try_from(*alternative)
                    .map_err(|_| SearchError::Limit("signed association index"))?;
                self.push(&signed.to_string())?;
            }
            self.push(")")?;
            for (predicate, kind) in plan.predicates().iter().zip(kinds) {
                let scope = self.bind(match predicate.scope() {
                    MemberScope::Component => "component",
                    MemberScope::Context => "context",
                })?;
                let name = self.bind(predicate.name())?;
                let ty = self.bind(kind)?;
                self.push(&format!(" AND arrayExists(m -> m.scope = {scope} AND m.name = {name} AND m.kind = {ty} AND "))?;
                match predicate
                    .operation(kind)
                    .ok_or(SearchError::Invalid("indexed kind absent"))?
                {
                    IndexedOperation::Equal(value) => {
                        let bound = self.bind(value)?;
                        self.push(&format!("m.equality = {bound}"))?;
                    }
                    IndexedOperation::Glob(pattern) => {
                        let bound = self.bind(pattern)?;
                        self.push(&format!("ifNull(match(m.text, {bound}), 0)"))?;
                    }
                    IndexedOperation::Range { lower, upper } => {
                        self.push("(")?;
                        if let Some((key, inclusive)) = lower {
                            self.comparison(if *inclusive { ">=" } else { ">" }, key)?;
                        }
                        if lower.is_some() && upper.is_some() {
                            self.push(" AND ")?;
                        }
                        if let Some((key, inclusive)) = upper {
                            self.comparison(if *inclusive { "<=" } else { "<" }, key)?;
                        }
                        self.push(")")?;
                    }
                }
                self.push(", members)")?;
            }
            self.push(")")?;
        }
        self.push(")")
    }
}

impl Table {
    /// Compile a window over matching physical rows. Counts are scoped to those
    /// rows; they do not count other global copies. matched_variants > 1 must be
    /// refused by the future historical reader. min(record) is a representative,
    /// not an admission verdict. The extra ID is a pagination sentinel.
    ///
    /// # Errors
    /// Refuses an index projection failure, unsupported internal association or
    /// an oversized query. No I/O, authorization or stored-record admission.
    pub fn search_statement(
        &self,
        lookup: &Lookup<'_, '_>,
        window: SearchWindow,
    ) -> Result<Statement, SearchError> {
        let plan = lookup.indexed().map_err(SearchError::Query)?;
        let mut compiler = Compiler {
            sql: String::new(),
            parameters: BTreeMap::new(),
            names: BTreeMap::new(),
            remaining: window.bytes,
        };
        compiler.push(&format!("SELECT id, min(record) AS representative_record, count() AS matched_copies, uniqExact(record) AS matched_variants FROM {} WHERE ",self.sql()))?;
        for (i, (column, value)) in [
            ("tenant", plan.tenant()),
            ("producer", plan.producer()),
            ("preparation", plan.preparation()),
            ("definition", plan.definition()),
            ("format", self.format()),
        ]
        .into_iter()
        .enumerate()
        {
            if i > 0 {
                compiler.push(" AND ")?;
            }
            let bound = compiler.bind(value)?;
            compiler.push(&format!("{column} = {bound}"))?;
        }
        if let Some(after) = window.after.as_deref() {
            let bound = compiler.bind(after)?;
            compiler.push(&format!(" AND id > {bound}"))?;
        }
        compiler.push(" AND ")?;
        compiler.filters(&plan)?;
        compiler.push(&format!(
            " GROUP BY id ORDER BY id LIMIT {}",
            window.limit + 1
        ))?;
        Ok(Statement {
            sql: compiler.sql,
            parameters: compiler.parameters,
        })
    }
}

#[cfg(feature = "analytics")]
pub mod arrow;
