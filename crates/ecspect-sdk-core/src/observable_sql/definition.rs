//! Complete supported definition and stable table identity. Metadata visibility,
//! terminal query completion and host protection against concurrent DDL remain
//! transport/host obligations; this module does not create a lock or authority.
use super::{Statement, Table, TableError};

/// Exactly one row from definition_statement, decoded without coercion.
#[derive(Clone, Copy, Debug)]
pub struct Definition<'a> {
    pub uuid: &'a str,
    pub matches_expected: bool,
    pub dependencies_database: &'a [&'a str],
    pub dependencies_table: &'a [&'a str],
}

/// Identity includes the supported configuration, not merely a reusable table name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableIdentity {
    table: String,
    uuid: String,
    definition: String,
}
impl TableIdentity {
    pub fn table(&self) -> &str {
        &self.table
    }
    pub fn uuid(&self) -> &str {
        &self.uuid
    }
}

pub(super) fn uuid(value: &str) -> bool {
    value.len() == 36
        && value != "00000000-0000-0000-0000-000000000000"
        && value.bytes().enumerate().all(|(i, byte)| {
            if [8, 13, 18, 23].contains(&i) {
                byte == b'-'
            } else {
                byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
            }
        })
}

impl Table {
    fn expected_definition(&self) -> String {
        // Only remove the creation guard we emitted; retain every other clause.
        self.setup_statement()
            .replacen("CREATE TABLE IF NOT EXISTS", "CREATE TABLE", 1)
    }
    /// Compare full definitions with the engine's parser, including column TTLs.
    /// UUID rendering inside the CREATE text is disabled; UUID identity is read
    /// separately. No untrusted definition or identifier is interpolated into SQL.
    pub fn definition_statement(&self) -> Statement {
        let mut statement = self.metadata("SELECT toString(uuid) AS uuid, formatQuerySingleLine(create_table_query) = formatQuerySingleLine({expected_definition:String}) AS matches_expected, dependencies_database, dependencies_table FROM system.tables WHERE database = {database:String} AND name = {table:String} SETTINGS show_table_uuid_in_table_create_query_if_not_nil = 0");
        statement
            .parameters
            .insert("expected_definition".into(), self.expected_definition());
        statement
    }
    /// # Errors
    /// Requires one nonzero canonical UUID, the exact supported definition, and
    /// no dependent materialized views. Run column and property checks as well.
    /// Missing metadata visibility is not evidence that dependencies are absent.
    pub fn check_definition(&self, rows: &[Definition<'_>]) -> Result<TableIdentity, TableError> {
        let [row] = rows else {
            return Err(TableError::Definition);
        };
        if !uuid(row.uuid)
            || !row.matches_expected
            || !row.dependencies_database.is_empty()
            || !row.dependencies_table.is_empty()
        {
            return Err(TableError::Definition);
        }
        Ok(TableIdentity {
            table: self.sql(),
            uuid: row.uuid.to_owned(),
            definition: self.expected_definition(),
        })
    }
    /// # Errors
    /// Refuses altered metadata/configuration or a replacement table UUID. This
    /// does not freeze metadata between the check and a later statement.
    pub fn check_identity(
        &self,
        expected: &TableIdentity,
        rows: &[Definition<'_>],
    ) -> Result<(), TableError> {
        if &self.check_definition(rows)? != expected {
            return Err(TableError::Identity);
        }
        Ok(())
    }
}
impl TableIdentity {
    #[cfg(feature = "antalya")]
    pub(super) fn belongs_to(&self, table: &Table) -> bool {
        self.table == table.sql() && self.definition == table.expected_definition()
    }
}
impl TableIdentity {
    #[cfg(feature = "antalya")]
    pub(super) fn configuration(&self) -> &str {
        &self.definition
    }
}
