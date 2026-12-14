use ecspect_sdk_core::observable_sql::{Table, TableError, definition::Definition};
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const UUID: &str = "18e7561a-d770-4378-9842-17bf25946a07";
fn row() -> Definition<'static> {
    Definition {
        uuid: UUID,
        matches_expected: true,
        dependencies_database: &[],
        dependencies_table: &[],
    }
}

#[test]
fn complete_definition_is_a_bound_parameter_and_uses_the_server_parser() -> Result {
    let table = Table::new("history.observations")?;
    let statement = table.definition_statement();
    assert!(
        statement
            .sql()
            .contains("formatQuerySingleLine(create_table_query)")
    );
    assert!(
        statement
            .sql()
            .contains("formatQuerySingleLine({expected_definition:String})")
    );
    assert!(
        statement
            .sql()
            .contains("dependencies_database, dependencies_table")
    );
    assert!(
        statement
            .sql()
            .contains("show_table_uuid_in_table_create_query_if_not_nil = 0")
    );
    assert!(!statement.sql().contains("CREATE TABLE"));
    assert_eq!(
        statement.parameters().get("expected_definition"),
        Some(
            &table
                .setup_statement()
                .replacen("CREATE TABLE IF NOT EXISTS", "CREATE TABLE", 1)
        )
    );
    Ok(())
}

#[test]
fn one_exact_definition_with_no_dependent_views_is_required() -> Result {
    let table = Table::new("history.observations")?;
    let identity = table.check_definition(&[row()])?;
    assert_eq!(identity.uuid(), UUID);
    assert_eq!(identity.table(), table.sql());
    assert!(matches!(
        table.check_definition(&[]),
        Err(TableError::Definition)
    ));
    assert!(matches!(
        table.check_definition(&[row(), row()]),
        Err(TableError::Definition)
    ));
    for bad in [
        Definition {
            matches_expected: false,
            ..row()
        },
        Definition {
            dependencies_database: &["other"],
            ..row()
        },
        Definition {
            dependencies_table: &["view"],
            ..row()
        },
        Definition {
            dependencies_database: &["other"],
            dependencies_table: &["view"],
            ..row()
        },
    ] {
        assert!(matches!(
            table.check_definition(&[bad]),
            Err(TableError::Definition)
        ));
    }
    Ok(())
}

#[test]
fn missing_zero_or_noncanonical_table_uuids_are_refused() -> Result {
    let table = Table::new("history.observations")?;
    for uuid in [
        "",
        "00000000-0000-0000-0000-000000000000",
        "18E7561A-D770-4378-9842-17BF25946A07",
        "../table",
        "18e7561a_d770-4378-9842-17bf25946a07",
        "18e7561a-d770-4378-9842-17bf25946a0z",
    ] {
        assert!(matches!(
            table.check_definition(&[Definition { uuid, ..row() }]),
            Err(TableError::Definition)
        ));
    }
    Ok(())
}

#[test]
fn recheck_detects_drop_recreate_and_changed_table_or_configuration() -> Result {
    let table = Table::new("history.observations")?;
    let identity = table.check_definition(&[row()])?;
    table.check_identity(&identity, &[row()])?;
    assert!(matches!(
        table.check_identity(
            &identity,
            &[Definition {
                uuid: "28e7561a-d770-4378-9842-17bf25946a07",
                ..row()
            }]
        ),
        Err(TableError::Identity)
    ));
    let other = Table::new("history.other")?;
    assert!(matches!(
        other.check_identity(&identity, &[row()]),
        Err(TableError::Identity)
    ));
    let iceberg = Table::iceberg_local("history.observations", "/user_files/history")?;
    assert!(matches!(
        iceberg.check_identity(&identity, &[row()]),
        Err(TableError::Identity)
    ));
    assert!(matches!(
        table.check_identity(
            &identity,
            &[Definition {
                matches_expected: false,
                ..row()
            }]
        ),
        Err(TableError::Definition)
    ));
    Ok(())
}

#[test]
fn iceberg_directory_remains_exact_in_the_expected_definition() -> Result {
    let table = Table::iceberg_local("history.observations", "/user_files/history")?;
    let query = table.definition_statement();
    assert!(
        query
            .parameters()
            .get("expected_definition")
            .is_some_and(|s| s.contains("IcebergLocal('/user_files/history')"))
    );
    let identity = table.check_definition(&[row()])?;
    let changed = Table::iceberg_local("history.observations", "/user_files/other")?;
    assert!(matches!(
        changed.check_identity(&identity, &[row()]),
        Err(TableError::Identity)
    ));
    Ok(())
}
