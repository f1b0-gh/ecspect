use ecspect_sdk_core::observable_sql::{Column, Properties, Table, TableError};
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn columns(table: &Table) -> Vec<Column<'_>> {
    table
        .columns()
        .iter()
        .map(|&(name, kind)| Column {
            name,
            kind,
            default_kind: "",
            default_expression: "",
        })
        .collect()
}

#[test]
fn only_explicit_bounded_ascii_identifiers_are_interpolated() -> Result {
    let table = Table::new("telemetry.observations_1")?;
    assert_eq!(table.sql(), "`telemetry`.`observations_1`");
    for invalid in [
        "",
        "table",
        ".x",
        "x.",
        "x.y.z",
        "_db.t",
        "db.1t",
        "db.é",
        "db.t`",
        "db.t;DROP",
        "db.t\n",
    ] {
        assert!(
            matches!(Table::new(invalid), Err(TableError::Invalid(_))),
            "{invalid:?}"
        );
    }
    assert!(Table::new(&format!("{}.t", "a".repeat(128))).is_ok());
    assert!(Table::new(&format!("{}.t", "a".repeat(129))).is_err());
    Ok(())
}

#[test]
fn physical_contract_preserves_scope_and_avoids_lossy_numeric_slots() -> Result {
    let table = Table::new("db.obs")?;
    let names: Vec<_> = table.columns().iter().map(|c| c.0).collect();
    assert_eq!(
        names,
        [
            "id",
            "tenant",
            "producer",
            "preparation",
            "definition",
            "alternative",
            "owner",
            "format",
            "members",
            "record"
        ]
    );
    let ddl = table.setup_statement();
    assert!(ddl.contains("ORDER BY (tenant, producer, preparation, definition, id)"));
    assert!(ddl.contains("ordering Nullable(String)"));
    assert!(!ddl.contains("Float") && !ddl.contains("ReplacingMergeTree"));
    assert_eq!(table.format(), "ecspect-native-observation-table-v1");
    Ok(())
}

#[test]
fn column_preflight_rejects_order_types_missing_extra_and_computed_data() -> Result {
    let table = Table::new("db.obs")?;
    let good = columns(&table);
    table.check_columns(&good)?;
    let mut rows = good.clone();
    rows.swap(0, 1);
    assert!(table.check_columns(&rows).is_err());
    assert!(table.check_columns(&good[..good.len() - 1]).is_err());
    let mut rows = good.clone();
    rows.push(good[0]);
    assert!(table.check_columns(&rows).is_err());
    for (kind, default_kind, default_expression) in [
        ("UInt64", "", ""),
        ("String", "DEFAULT", "'x'"),
        ("String", "", "'x'"),
        ("String", "ALIAS", "tenant"),
    ] {
        let mut rows = good.clone();
        rows[0].kind = kind;
        rows[0].default_kind = default_kind;
        rows[0].default_expression = default_expression;
        assert!(
            matches!(table.check_columns(&rows), Err(TableError::Columns)),
            "{rows:?}"
        );
    }
    Ok(())
}

#[test]
fn merge_tree_preflight_rejects_changed_engine_order_or_storage_policy() -> Result {
    let table = Table::new("db.obs")?;
    let engine_full = "MergeTree ORDER BY (tenant, producer, preparation, definition, id) SETTINGS index_granularity = 8192";
    let good = Properties {
        engine: "MergeTree",
        sorting_key: "tenant, producer, preparation, definition, id",
        primary_key: "tenant, producer, preparation, definition, id",
        partition_key: "",
        sampling_key: "",
        engine_full,
    };
    table.check_properties(&[good])?;
    assert!(table.check_properties(&[]).is_err());
    assert!(table.check_properties(&[good, good]).is_err());
    for bad in [
        Properties {
            engine: "ReplacingMergeTree",
            ..good
        },
        Properties {
            sorting_key: "tenant, id",
            ..good
        },
        Properties {
            primary_key: "id",
            ..good
        },
        Properties {
            partition_key: "tenant",
            ..good
        },
        Properties {
            sampling_key: "cityHash64(id)",
            ..good
        },
        Properties {
            engine_full: "MergeTree ORDER BY id TTL now()",
            ..good
        },
    ] {
        assert!(matches!(
            table.check_properties(&[bad]),
            Err(TableError::Properties)
        ));
    }
    Ok(())
}

#[test]
fn iceberg_uses_the_same_exact_portable_columns_and_pins_its_directory() -> Result {
    let ordinary = Table::new("db.obs")?;
    let iceberg = Table::iceberg_local("db.obs", "/data/observations_1")?;
    assert_eq!(ordinary.columns(), iceberg.columns());
    assert!(
        iceberg
            .setup_statement()
            .ends_with("ENGINE = IcebergLocal('/data/observations_1')")
    );
    assert!(iceberg.requires_iceberg_write_setting());
    assert!(!ordinary.requires_iceberg_write_setting());
    let good = Properties {
        engine: "IcebergLocal",
        sorting_key: "",
        primary_key: "",
        partition_key: "",
        sampling_key: "",
        engine_full: "IcebergLocal('/data/observations_1')",
    };
    iceberg.check_properties(&[good])?;
    assert!(
        iceberg
            .check_properties(&[Properties {
                engine_full: "IcebergLocal('/data/other')",
                ..good
            }])
            .is_err()
    );
    assert!(ordinary.check_properties(&[good]).is_err());
    Ok(())
}

#[test]
fn iceberg_directory_cannot_inject_sql_or_traverse() {
    for path in [
        "data",
        "/",
        "/data/",
        "/data//x",
        "/data/../x",
        "/data/./x",
        "/data/x'y",
        "/data/x\\y",
        "/data/é",
        "/data/a b",
    ] {
        assert!(Table::iceberg_local("db.obs", path).is_err(), "{path:?}");
    }
    assert!(Table::iceberg_local("db.obs", &format!("/{}", "a".repeat(1023))).is_ok());
    assert!(Table::iceberg_local("db.obs", &format!("/{}", "a".repeat(1024))).is_err());
}

#[test]
fn metadata_queries_bind_identifiers_as_values_and_request_default_expressions() -> Result {
    let table = Table::new("private_tenant.unique_table")?;
    for statement in [table.columns_statement(), table.properties_statement()] {
        assert!(!statement.sql().contains("private_tenant"));
        assert!(!statement.sql().contains("unique_table"));
        assert!(statement.sql().contains("{database:String}"));
        assert!(statement.sql().contains("{table:String}"));
        assert_eq!(
            statement.parameters().get("database").map(String::as_str),
            Some("private_tenant")
        );
        assert_eq!(
            statement.parameters().get("table").map(String::as_str),
            Some("unique_table")
        );
        assert_eq!(statement.parameters().len(), 2);
    }
    assert!(
        table
            .columns_statement()
            .sql()
            .contains("default_expression")
    );
    assert!(
        table
            .columns_statement()
            .sql()
            .ends_with("ORDER BY position")
    );
    Ok(())
}
