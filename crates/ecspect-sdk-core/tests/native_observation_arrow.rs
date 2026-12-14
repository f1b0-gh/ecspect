#![cfg(feature = "analytics")]
use arrow_array::{
    ArrayRef, RecordBatch, StringArray, UInt8Array,
    builder::{ListBuilder, StringBuilder},
};
use ecspect_sdk_core::observable_sql::{Table, arrow::ResponseError};
use std::{error::Error, sync::Arc};

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;
const UUID: &str = "01234567-89ab-cdef-0123-456789abcdef";

fn strings(values: &[&str]) -> ArrayRef {
    Arc::new(StringArray::from(values.to_vec()))
}
fn batch(fields: &[(&str, ArrayRef)]) -> Result<RecordBatch> {
    Ok(RecordBatch::try_from_iter(fields.iter().cloned())?)
}
fn columns(table: &Table) -> Result<RecordBatch> {
    batch(&[
        (
            "name",
            strings(&table.columns().iter().map(|c| c.0).collect::<Vec<_>>()),
        ),
        (
            "type",
            strings(&table.columns().iter().map(|c| c.1).collect::<Vec<_>>()),
        ),
        ("default_kind", strings(&[""; 10])),
        ("default_expression", strings(&[""; 10])),
    ])
}
fn properties() -> Result<RecordBatch> {
    batch(&[
        ("engine", strings(&["MergeTree"])),
        (
            "sorting_key",
            strings(&["tenant, producer, preparation, definition, id"]),
        ),
        (
            "primary_key",
            strings(&["tenant, producer, preparation, definition, id"]),
        ),
        ("partition_key", strings(&[""])),
        ("sampling_key", strings(&[""])),
        (
            "engine_full",
            strings(&[
                "MergeTree ORDER BY (tenant, producer, preparation, definition, id) SETTINGS index_granularity = 8192",
            ]),
        ),
    ])
}
fn list(values: &[&str]) -> ArrayRef {
    let mut builder = ListBuilder::new(StringBuilder::new());
    for value in values {
        builder.values().append_value(value);
    }
    builder.append(true);
    Arc::new(builder.finish())
}
fn definition(matched: u8, dependencies: &[&str]) -> Result<RecordBatch> {
    batch(&[
        ("uuid", strings(&[UUID])),
        (
            "matches_expected",
            Arc::new(UInt8Array::from(vec![matched])),
        ),
        ("dependencies_database", list(dependencies)),
        ("dependencies_table", list(dependencies)),
    ])
}
fn replace(input: &RecordBatch, index: usize, name: &str, values: ArrayRef) -> Result<RecordBatch> {
    let schema = input.schema();
    let mut fields = schema
        .fields()
        .iter()
        .zip(input.columns())
        .map(|(f, a)| (f.name().as_str(), a.clone()))
        .collect::<Vec<_>>();
    *fields.get_mut(index).ok_or("column absent")? = (name, values);
    batch(&fields)
}

#[test]
fn split_arrow_metadata_preserves_order_and_table_uuid() -> Result {
    let table = Table::new("db.observations")?;
    let columns = columns(&table)?;
    let identity = table.check_arrow_metadata(
        &[columns.slice(0, 3), columns.slice(3, 7)],
        &[properties()?],
        &[definition(1, &[])?],
    )?;
    assert_eq!(identity.uuid(), UUID);
    assert_eq!(identity.table(), "`db`.`observations`");
    Ok(())
}

#[test]
fn field_names_types_and_actual_nulls_are_not_coerced() -> Result {
    let table = Table::new("db.observations")?;
    let columns = columns(&table)?;
    for malformed in [
        replace(
            &columns,
            0,
            "other",
            columns.columns().first().ok_or("column absent")?.clone(),
        )?,
        replace(&columns, 0, "name", Arc::new(UInt8Array::from(vec![1; 10])))?,
        replace(
            &columns,
            2,
            "default_kind",
            Arc::new(StringArray::from(vec![None::<&str>; 10])),
        )?,
    ] {
        assert!(matches!(
            table.check_arrow_metadata(&[malformed], &[properties()?], &[definition(1, &[])?]),
            Err(ResponseError::Shape(_))
        ));
    }
    let invalid_empty =
        replace(&columns, 0, "name", Arc::new(UInt8Array::from(vec![1; 10])))?.slice(0, 0);
    assert!(
        table
            .check_arrow_metadata(
                &[invalid_empty, columns],
                &[properties()?],
                &[definition(1, &[])?]
            )
            .is_err()
    );
    Ok(())
}

#[test]
fn metadata_changes_and_invalid_match_bytes_are_refused() -> Result {
    let table = Table::new("db.observations")?;
    for matched in [0, 2, 255] {
        assert!(
            table
                .check_arrow_metadata(
                    &[columns(&table)?],
                    &[properties()?],
                    &[definition(matched, &[])?]
                )
                .is_err()
        );
    }
    assert!(
        table
            .check_arrow_metadata(
                &[columns(&table)?],
                &[properties()?],
                &[definition(1, &["dependent"])?]
            )
            .is_err()
    );
    let wrong_engine = replace(
        &properties()?,
        0,
        "engine",
        strings(&["ReplacingMergeTree"]),
    )?;
    assert!(
        table
            .check_arrow_metadata(&[columns(&table)?], &[wrong_engine], &[definition(1, &[])?])
            .is_err()
    );
    let defaulted = replace(
        &columns(&table)?,
        2,
        "default_kind",
        strings(&["DEFAULT"; 10]),
    )?;
    assert!(
        table
            .check_arrow_metadata(&[defaulted], &[properties()?], &[definition(1, &[])?])
            .is_err()
    );
    Ok(())
}

#[test]
fn missing_duplicate_rows_and_excess_empty_batches_are_refused() -> Result {
    let table = Table::new("db.observations")?;
    let columns = columns(&table)?;
    for rows in [
        vec![],
        vec![columns.slice(0, 9)],
        vec![columns.clone(), columns.slice(0, 1)],
    ] {
        assert!(
            table
                .check_arrow_metadata(&rows, &[properties()?], &[definition(1, &[])?])
                .is_err()
        );
    }
    assert!(
        table
            .check_arrow_metadata(std::slice::from_ref(&columns), &[], &[definition(1, &[])?])
            .is_err()
    );
    assert!(
        table
            .check_arrow_metadata(
                std::slice::from_ref(&columns),
                &[properties()?, properties()?],
                &[definition(1, &[])?]
            )
            .is_err()
    );
    assert!(
        table
            .check_arrow_metadata(std::slice::from_ref(&columns), &[properties()?], &[])
            .is_err()
    );
    assert!(
        table
            .check_arrow_metadata(
                std::slice::from_ref(&columns),
                &[properties()?],
                &[definition(1, &[])?, definition(1, &[])?]
            )
            .is_err()
    );
    let mut empty = vec![columns.slice(0, 0); 64];
    empty.push(columns);
    assert!(matches!(
        table.check_arrow_metadata(&empty, &[properties()?], &[definition(1, &[])?]),
        Err(ResponseError::Limit(_))
    ));
    Ok(())
}

#[test]
fn oversized_metadata_text_and_null_dependency_arrays_are_refused() -> Result {
    let table = Table::new("db.observations")?;
    let long = "x".repeat(65_537);
    let oversized = replace(&properties()?, 5, "engine_full", strings(&[&long]))?;
    assert!(matches!(
        table.check_arrow_metadata(&[columns(&table)?], &[oversized], &[definition(1, &[])?]),
        Err(ResponseError::Limit(_))
    ));
    let mut builder = ListBuilder::new(StringBuilder::new());
    builder.append(false);
    let null = replace(
        &definition(1, &[])?,
        2,
        "dependencies_database",
        Arc::new(builder.finish()),
    )?;
    assert!(
        table
            .check_arrow_metadata(&[columns(&table)?], &[properties()?], &[null])
            .is_err()
    );
    Ok(())
}
