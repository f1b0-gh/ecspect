//! Physical observable table contract, adapted from the previous Antalya store.
//! Construction and metadata checks perform no I/O. The transport must obtain
//! metadata with terminal query confirmation and check both result sets before
//! writing. This does not admit historical records or authorize publication.
use std::{collections::BTreeMap, error::Error, fmt};

const MEMBERS: &str = "Array(Tuple(scope String, name String, kind String, equality String, ordering Nullable(String), text Nullable(String)))";
const COLUMNS: [(&str, &str); 10] = [
    ("id", "String"),
    ("tenant", "String"),
    ("producer", "String"),
    ("preparation", "String"),
    ("definition", "String"),
    ("alternative", "Int64"),
    ("owner", "String"),
    ("format", "String"),
    ("members", MEMBERS),
    ("record", "String"),
];
const SORT: &str = "tenant, producer, preparation, definition, id";
const MERGE_TREE: &str = "MergeTree ORDER BY (tenant, producer, preparation, definition, id) SETTINGS index_granularity = 8192";

#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TableError {
    Invalid(&'static str),
    Columns,
    Properties,
    Definition,
    Identity,
}
impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(reason) => write!(f, "invalid observable table: {reason}"),
            Self::Columns => f.write_str("observable table columns or defaults differ"),
            Self::Properties => f.write_str("observable table engine or properties differ"),
            Self::Definition => {
                f.write_str("observable table full definition, UUID or dependencies differ")
            }
            Self::Identity => {
                f.write_str("observable table identity or supported configuration changed")
            }
        }
    }
}
impl Error for TableError {}

/// An ordered system.columns result. A transport must reject malformed rows.
#[derive(Debug, Clone, Copy)]
pub struct Column<'a> {
    pub name: &'a str,
    pub kind: &'a str,
    pub default_kind: &'a str,
    pub default_expression: &'a str,
}

/// A system.tables result; exactly one row is required by the preflight.
#[derive(Debug, Clone, Copy)]
pub struct Properties<'a> {
    pub engine: &'a str,
    pub sorting_key: &'a str,
    pub primary_key: &'a str,
    pub partition_key: &'a str,
    pub sampling_key: &'a str,
    pub engine_full: &'a str,
}

/// SQL plus separately bound String parameters. No values are interpolated.
pub struct Statement {
    sql: String,
    parameters: BTreeMap<String, String>,
}
impl Statement {
    pub fn sql(&self) -> &str {
        &self.sql
    }
    pub fn parameters(&self) -> &BTreeMap<String, String> {
        &self.parameters
    }
}

/// One explicitly named table. Both engines use portable exact String indexes;
/// the original occurrence is retained once in record. Physical duplicates are
/// not collapsed by the MergeTree engine. Search/publication must account for
/// them explicitly. No snapshot or physical storage-size guarantee is implied.
pub struct Table {
    database: String,
    name: String,
    iceberg_directory: Option<String>,
}
impl Table {
    /// # Errors
    /// Requires database.table, each 1..128 ASCII bytes, starting with a letter
    /// and containing only letters, digits and underscores.
    pub fn new(table: &str) -> Result<Self, TableError> {
        let (database, name) = table
            .split_once('.')
            .ok_or(TableError::Invalid("database.table required"))?;
        for part in [database, name] {
            if part.is_empty()
                || part.len() > 128
                || !part.as_bytes()[0].is_ascii_alphabetic()
                || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                return Err(TableError::Invalid("identifier"));
            }
        }
        Ok(Self {
            database: database.into(),
            name: name.into(),
            iceberg_directory: None,
        })
    }

    /// Caller-supplied absolute server directory; no client filesystem access.
    /// The server must enforce its own allowed root and write permission.
    ///
    /// # Errors
    /// Refuses paths over 1024 bytes, empty segments, traversal, non-ASCII or
    /// characters outside letters/digits/underscore/hyphen in each segment.
    pub fn iceberg_local(table: &str, directory: &str) -> Result<Self, TableError> {
        let mut result = Self::new(table)?;
        let path = directory
            .strip_prefix('/')
            .ok_or(TableError::Invalid("absolute server directory required"))?;
        if directory.len() > 1024
            || path.split('/').any(|part| {
                part.is_empty()
                    || !part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
            })
        {
            return Err(TableError::Invalid("server directory"));
        }
        result.iceberg_directory = Some(directory.into());
        Ok(result)
    }

    pub fn sql(&self) -> String {
        format!("`{}`.`{}`", self.database, self.name)
    }
    pub fn columns(&self) -> &'static [(&'static str, &'static str)] {
        &COLUMNS
    }
    pub fn format(&self) -> &'static str {
        "ecspect-native-observation-table-v1"
    }
    pub fn requires_iceberg_write_setting(&self) -> bool {
        self.iceberg_directory.is_some()
    }
    fn engine_full(&self) -> String {
        match &self.iceberg_directory {
            Some(directory) => format!("IcebergLocal('{directory}')"),
            None => MERGE_TREE.into(),
        }
    }
    /// Reviewable creation statement. Existing tables still require preflight.
    pub fn setup_statement(&self) -> String {
        let columns = COLUMNS
            .iter()
            .map(|(name, kind)| format!("`{name}` {kind}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "CREATE TABLE IF NOT EXISTS {} ({columns}) ENGINE = {}",
            self.sql(),
            self.engine_full()
        )
    }
    fn metadata(&self, sql: &'static str) -> Statement {
        Statement {
            sql: sql.into(),
            parameters: BTreeMap::from([
                ("database".into(), self.database.clone()),
                ("table".into(), self.name.clone()),
            ]),
        }
    }
    pub fn columns_statement(&self) -> Statement {
        self.metadata("SELECT name, type, default_kind, default_expression FROM system.columns WHERE database = {database:String} AND table = {table:String} ORDER BY position")
    }
    pub fn properties_statement(&self) -> Statement {
        self.metadata("SELECT engine, sorting_key, primary_key, partition_key, sampling_key, engine_full FROM system.tables WHERE database = {database:String} AND name = {table:String}")
    }
    /// # Errors
    /// Refuses any missing/extra/reordered/retyped column and every default,
    /// materialized or alias expression. Callers must preserve query row order.
    pub fn check_columns(&self, columns: &[Column<'_>]) -> Result<(), TableError> {
        if columns.len() != COLUMNS.len()
            || columns.iter().zip(COLUMNS).any(|(actual, (name, kind))| {
                actual.name != name
                    || actual.kind != kind
                    || !actual.default_kind.is_empty()
                    || !actual.default_expression.is_empty()
            })
        {
            return Err(TableError::Columns);
        }
        Ok(())
    }
    /// # Errors
    /// Requires the exact supported engine configuration. New server renderings
    /// fail closed until reviewed. This does not certify privileges, column TTLs,
    /// concurrency, disk durability, a query snapshot or the data already stored.
    pub fn check_properties(&self, rows: &[Properties<'_>]) -> Result<(), TableError> {
        let [row] = rows else {
            return Err(TableError::Properties);
        };
        let (engine, sort) = if self.iceberg_directory.is_some() {
            ("IcebergLocal", "")
        } else {
            ("MergeTree", SORT)
        };
        if row.engine != engine
            || row.sorting_key != sort
            || row.primary_key != sort
            || !row.partition_key.is_empty()
            || !row.sampling_key.is_empty()
            || row.engine_full != self.engine_full()
        {
            return Err(TableError::Properties);
        }
        Ok(())
    }
}

/// Bounded data framing using the SDK's existing analytical JSON dependency.
#[cfg(feature = "analytics")]
pub mod rows;

/// Parameterized windows over admitted native lookup operations.
pub mod search;

/// Complete supported definition and stable table UUID.
pub mod definition;

#[cfg(feature = "analytics")]
pub mod arrow;

#[cfg(feature = "antalya")]
pub mod antalya;

#[cfg(feature = "analytics")]
pub mod readback;
