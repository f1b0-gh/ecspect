#![cfg(feature = "analytics")]
use arrow_array::{ArrayRef, RecordBatch, StringArray, UInt64Array};
use arrow_schema::{DataType, Field, Schema};
use ecspect_core::{
    analytics::observations::{PreparationPlan, StorageLimits},
    raw_document::RawDocument,
};
use ecspect_sdk_core::observable_sql::{
    Table,
    readback::ReadbackRow,
    rows::{FrameLimits, InsertCommand},
};
use serde_json::{Value, json};
use std::sync::Arc;
#[path = "native_observation_fixtures/query.rs"]
mod fixtures;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
type Owned = (String, String, u64, u64);

fn frames(table: &Table, name: &str, raw: &[u8], rows: usize) -> Result<Vec<InsertCommand>> {
    let p = fixtures::plans()?;
    assert!(PreparationPlan::new(&p.dataset, &p.foreign, "raw", &[name]).is_err());
    let names = [name];
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &names)?;
    let doc = RawDocument::parse(raw)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    Ok(table.insert_commands(
        &batch,
        FrameLimits {
            rows_per_command: rows,
            ..FrameLimits::default()
        },
    )?)
}
fn frame(table: &Table) -> Result<InsertCommand> {
    frames(table, "answer", fixtures::DNS, 500)?
        .pop()
        .ok_or("frame".into())
}
fn expected(frame: &InsertCommand) -> Result<Vec<Owned>> {
    let body = frame
        .statement()
        .split_once("FORMAT JSONEachRow\n")
        .ok_or("frame body")?
        .1;
    let mut result: Vec<Owned> = Vec::new();
    for line in body.lines() {
        let value: Value = serde_json::from_str(line)?;
        let members: Vec<_> = value["members"]
            .as_array()
            .ok_or("members")?
            .iter()
            .map(|m| {
                json!([
                    m["scope"],
                    m["name"],
                    m["kind"],
                    m["equality"],
                    m["ordering"],
                    m["text"]
                ])
            })
            .collect();
        let physical = json!([
            value["id"],
            value["tenant"],
            value["producer"],
            value["preparation"],
            value["definition"],
            value["alternative"]
                .as_i64()
                .ok_or("alternative")?
                .to_string(),
            value["owner"],
            value["format"],
            members,
            value["record"]
        ]);
        result.push((
            value["id"].as_str().ok_or("id")?.into(),
            serde_json::to_string(&physical)?,
            1,
            1,
        ));
    }
    result.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(result)
}
fn borrowed(rows: &[Owned]) -> Vec<ReadbackRow<'_>> {
    rows.iter()
        .map(|r| ReadbackRow {
            id: &r.0,
            representative_row: &r.1,
            physical_copies: r.2,
            physical_variants: r.3,
        })
        .collect()
}
fn arrow(rows: &[Owned]) -> Result<RecordBatch> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Utf8, false),
        Field::new("representative_row", DataType::Utf8, false),
        Field::new("physical_copies", DataType::UInt64, false),
        Field::new("physical_variants", DataType::UInt64, false),
    ]));
    let arrays: Vec<ArrayRef> = vec![
        Arc::new(StringArray::from(
            rows.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
        )),
        Arc::new(StringArray::from(
            rows.iter().map(|r| r.1.as_str()).collect::<Vec<_>>(),
        )),
        Arc::new(UInt64Array::from(
            rows.iter().map(|r| r.2).collect::<Vec<_>>(),
        )),
        Arc::new(UInt64Array::from(
            rows.iter().map(|r| r.3).collect::<Vec<_>>(),
        )),
    ];
    Ok(RecordBatch::try_new(schema, arrays)?)
}

#[test]
fn exact_rows_and_arrow_batches_preserve_all_physical_columns() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let rows = expected(&frame)?;
    let report = plan.verify_rows(&borrowed(&rows))?;
    assert_eq!(report.expected_rows(), 2);
    assert_eq!(report.physical_copies(), 2);
    assert_eq!(report.excess_copies(), 0);
    assert_eq!(report.row_range(), frame.row_range());
    let report = plan.verify_arrow(&[arrow(&rows[..1])?, arrow(&rows[1..])?])?;
    assert_eq!(report.physical_copies(), 2);
    Ok(())
}
#[test]
fn query_binds_scope_and_ids_without_filtering_away_conflicts() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let statement = plan.statement();
    assert!(statement.sql().contains("FROM `db`.`obs`"));
    assert!(statement.sql().contains("GROUP BY id ORDER BY id LIMIT 3"));
    assert!(statement.sql().contains("uniqExact("));
    assert!(statement.sql().contains("toString(alternative)"));
    let filter = statement
        .sql()
        .split_once(" WHERE ")
        .ok_or("where")?
        .1
        .split_once(" GROUP BY ")
        .ok_or("group")?
        .0;
    assert!(!filter.contains("preparation"));
    assert!(!filter.contains("definition"));
    assert!(!filter.contains("record"));
    assert!(!filter.contains("members"));
    for row in expected(&frame)? {
        assert!(!statement.sql().contains(&row.0));
        assert!(statement.parameters().values().any(|v| v == &row.0));
    }
    assert!(statement.parameters().values().any(|v| v == "tenant"));
    assert!(statement.parameters().values().any(|v| v == "producer"));
    assert!(Table::new("db.foreign")?.readback_plan(&frame).is_err());
    Ok(())
}
#[test]
fn missing_extra_foreign_duplicate_and_unsorted_ids_refuse_atomically() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let rows = expected(&frame)?;
    assert!(plan.verify_rows(&[]).is_err());
    assert!(plan.verify_rows(&borrowed(&rows[..1])).is_err());
    let mut other = rows.clone();
    other.push(rows[0].clone());
    assert!(plan.verify_rows(&borrowed(&other)).is_err());
    let mut other = rows.clone();
    other[1] = other[0].clone();
    assert!(plan.verify_rows(&borrowed(&other)).is_err());
    let mut other = rows.clone();
    other.reverse();
    assert!(plan.verify_rows(&borrowed(&other)).is_err());
    let mut other = rows.clone();
    other[0].0 = "0".repeat(64);
    assert!(plan.verify_rows(&borrowed(&other)).is_err());
    Ok(())
}
#[test]
fn every_physical_field_and_member_is_checked() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let rows = expected(&frame)?;
    for index in 0..10 {
        let mut changed = rows.clone();
        let mut image: Value = serde_json::from_str(&changed[0].1)?;
        image[index] = json!("changed");
        changed[0].1 = serde_json::to_string(&image)?;
        assert!(
            plan.verify_rows(&borrowed(&changed)).is_err(),
            "field {index}"
        );
    }
    for index in 0..6 {
        let mut changed = rows.clone();
        let mut image: Value = serde_json::from_str(&changed[0].1)?;
        image[8][0][index] = json!("changed");
        changed[0].1 = serde_json::to_string(&image)?;
        assert!(
            plan.verify_rows(&borrowed(&changed)).is_err(),
            "member {index}"
        );
    }
    let mut changed = rows.clone();
    let mut image: Value = serde_json::from_str(&changed[0].1)?;
    image[8].as_array_mut().ok_or("members")?.reverse();
    changed[0].1 = serde_json::to_string(&image)?;
    assert!(plan.verify_rows(&borrowed(&changed)).is_err());
    Ok(())
}
#[test]
fn original_number_tokens_remain_exact_but_outer_json_spacing_can_differ() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frames(&table, "pid", fixtures::PID, 500)?
        .pop()
        .ok_or("pid frame")?;
    let plan = table.readback_plan(&frame)?;
    let mut rows = expected(&frame)?;
    assert!(rows[0].1.contains("9007199254740993.0"));
    let value: Value = serde_json::from_str(&rows[0].1)?;
    rows[0].1 = serde_json::to_string_pretty(&value)?;
    assert!(plan.verify_rows(&borrowed(&rows)).is_ok());
    rows[0].1 = rows[0].1.replace("9007199254740993.0", "9007199254740993");
    assert!(plan.verify_rows(&borrowed(&rows)).is_err());
    Ok(())
}
#[test]
fn identical_physical_copies_are_reported_and_conflicts_or_overflow_refuse() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let mut rows = expected(&frame)?;
    rows[0].2 = 3;
    let report = plan.verify_rows(&borrowed(&rows))?;
    assert_eq!(report.physical_copies(), 4);
    assert_eq!(report.excess_copies(), 2);
    for copies in [0, u64::MAX] {
        let mut changed = rows.clone();
        changed[0].2 = copies;
        assert!(plan.verify_rows(&borrowed(&changed)).is_err());
    }
    for variants in [0, 2, u64::MAX] {
        let mut changed = rows.clone();
        changed[1].3 = variants;
        assert!(plan.verify_rows(&borrowed(&changed)).is_err());
    }
    Ok(())
}
#[test]
fn malformed_images_and_large_rows_are_refused() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let rows = expected(&frame)?;
    for value in [
        "{".into(),
        "null".into(),
        "[]".into(),
        " ".repeat(1024 * 1024 + 1),
    ] {
        let mut changed = rows.clone();
        changed[0].1 = value;
        assert!(plan.verify_rows(&borrowed(&changed)).is_err());
    }
    Ok(())
}
#[test]
fn fragmented_frame_keeps_original_range() -> Result {
    let table = Table::new("db.obs")?;
    let frames = frames(&table, "answer", fixtures::DNS, 1)?;
    assert_eq!(frames.len(), 2);
    for (index, frame) in frames.iter().enumerate() {
        let plan = table.readback_plan(frame)?;
        let report = plan.verify_rows(&borrowed(&expected(frame)?))?;
        assert_eq!(report.row_range(), index..index + 1);
        assert_eq!(report.expected_rows(), 1);
    }
    Ok(())
}
#[test]
fn arrow_requires_schema_no_nulls_and_bounded_batch_population() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let rows = expected(&frame)?;
    let batch = arrow(&rows)?;
    assert!(plan.verify_arrow(&[]).is_err());
    assert!(plan.verify_arrow(&vec![arrow(&[])?; 257]).is_err());
    let wrong = RecordBatch::try_new(
        Arc::new(Schema::new(vec![Field::new("row", DataType::Utf8, false)])),
        vec![batch.column(0).clone()],
    )?;
    assert!(plan.verify_arrow(&[wrong]).is_err());
    let mut arrays = batch.columns().to_vec();
    arrays[0] = Arc::new(StringArray::from(vec![Some(rows[0].0.as_str()), None]));
    let mut fields = batch.schema().fields().to_vec();
    fields[0] = Arc::new(Field::new("id", DataType::Utf8, true));
    let null = RecordBatch::try_new(Arc::new(Schema::new(fields)), arrays)?;
    assert!(plan.verify_arrow(&[null]).is_err());
    assert!(
        plan.verify_arrow(&[arrow(&rows[1..])?, arrow(&rows[..1])?])
            .is_err()
    );
    assert!(
        plan.verify_arrow(&[arrow(&rows[..1])?, arrow(&rows[..1])?])
            .is_err()
    );
    Ok(())
}

#[test]
fn total_text_budget_covers_ids_and_all_arrow_batches() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let mut rows = expected(&frame)?;
    assert_eq!(rows.len(), 2);
    let first_padding = 1024 * 1024 - rows[0].1.len();
    rows[0].1.push_str(&" ".repeat(first_padding));
    assert!(plan.verify_rows(&borrowed(&rows)).is_ok());
    assert!(
        plan.verify_arrow(&[arrow(&rows[..1])?, arrow(&rows[1..])?])
            .is_ok()
    );
    let second_padding = 1024 * 1024 - rows[1].1.len();
    rows[1].1.push_str(&" ".repeat(second_padding));
    assert!(plan.verify_rows(&borrowed(&rows)).is_err());
    assert!(
        plan.verify_arrow(&[arrow(&rows[..1])?, arrow(&rows[1..])?])
            .is_err()
    );
    Ok(())
}

#[test]
fn stream_accepts_complete_batches_and_releases_their_arrow_buffers() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let rows = expected(&frame)?;
    let mut stream = plan.accumulator();
    let batch = arrow(&rows[..1])?;
    let buffer = Arc::downgrade(batch.column(1));
    stream.push_arrow(&batch)?;
    drop(batch);
    assert!(
        buffer.upgrade().is_none(),
        "accepted Arrow storage was retained"
    );
    stream.push_arrow(&arrow(&rows[1..])?)?;
    let report = stream.finish()?;
    assert_eq!(report.expected_rows(), 2);
    assert_eq!(report.physical_copies(), 2);
    assert_eq!(report.excess_copies(), 0);
    Ok(())
}

#[test]
fn stream_missing_tail_and_absent_response_never_finish() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let rows = expected(&frame)?;
    assert!(plan.accumulator().finish().is_err());
    let mut stream = plan.accumulator();
    stream.push_rows(&borrowed(&rows[..1]))?;
    assert!(stream.finish().is_err());
    Ok(())
}

#[test]
fn stream_conflict_is_permanent_even_if_followed_by_correct_rows() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let rows = expected(&frame)?;
    let mut altered = rows[1..].to_vec();
    altered[0].1 = "null".into();
    let mut stream = plan.accumulator();
    stream.push_rows(&borrowed(&rows[..1]))?;
    assert!(stream.push_rows(&borrowed(&altered)).is_err());
    assert!(stream.push_rows(&borrowed(&rows[1..])).is_err());
    assert!(stream.finish().is_err());
    Ok(())
}

#[test]
fn stream_duplicate_or_reordered_ids_across_batches_are_permanent_errors() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let rows = expected(&frame)?;
    let mut stream = plan.accumulator();
    stream.push_arrow(&arrow(&rows[..1])?)?;
    assert!(stream.push_arrow(&arrow(&rows[..1])?).is_err());
    assert!(stream.push_arrow(&arrow(&rows[1..])?).is_err());
    assert!(stream.finish().is_err());
    let mut stream = plan.accumulator();
    assert!(stream.push_arrow(&arrow(&rows[1..])?).is_err());
    assert!(stream.push_arrow(&arrow(&rows[..1])?).is_err());
    assert!(stream.finish().is_err());
    Ok(())
}

#[test]
fn stream_counts_empty_batches_and_rejects_after_the_hard_bound() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let rows = expected(&frame)?;
    let empty = arrow(&[])?;
    let mut accepted = plan.accumulator();
    accepted.push_rows(&borrowed(&rows))?;
    for _ in 0..255 {
        accepted.push_arrow(&empty)?;
    }
    assert_eq!(accepted.finish()?.physical_copies(), 2);
    let mut refused = plan.accumulator();
    refused.push_rows(&borrowed(&rows))?;
    for _ in 0..255 {
        refused.push_arrow(&empty)?;
    }
    assert!(refused.push_arrow(&empty).is_err());
    assert!(refused.finish().is_err());
    Ok(())
}

#[test]
fn stream_total_text_budget_survives_release_of_previous_batches() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let mut rows = expected(&frame)?;
    for row in &mut rows {
        let padding = 1024 * 1024 - row.1.len();
        row.1.push_str(&" ".repeat(padding));
    }
    let mut stream = plan.accumulator();
    stream.push_arrow(&arrow(&rows[..1])?)?;
    assert!(stream.push_arrow(&arrow(&rows[1..])?).is_err());
    assert!(stream.finish().is_err());
    Ok(())
}

#[test]
fn stream_schema_error_cannot_be_replaced_by_a_later_good_batch() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let rows = expected(&frame)?;
    let batch = arrow(&rows)?;
    let malformed = RecordBatch::try_new(
        Arc::new(Schema::new(vec![Field::new("row", DataType::Utf8, false)])),
        vec![batch.column(0).clone()],
    )?;
    let mut stream = plan.accumulator();
    assert!(stream.push_arrow(&malformed).is_err());
    assert!(stream.push_arrow(&batch).is_err());
    assert!(stream.finish().is_err());
    Ok(())
}

#[test]
fn stream_counter_overflow_cannot_produce_a_partial_report() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let plan = table.readback_plan(&frame)?;
    let mut rows = expected(&frame)?;
    rows[0].2 = u64::MAX;
    let mut stream = plan.accumulator();
    stream.push_rows(&borrowed(&rows[..1]))?;
    assert!(stream.push_rows(&borrowed(&rows[1..])).is_err());
    assert!(stream.finish().is_err());
    Ok(())
}

// The explicit static return rules out a hidden borrow of a local read plan.
fn owned_checker(
    table: &Table,
    frame: &InsertCommand,
) -> Result<ecspect_sdk_core::observable_sql::readback::ReadbackAccumulator<'static>> {
    Ok(table.readback_plan(frame)?.into_accumulator())
}

#[test]
fn owned_checker_moves_with_partial_progress_and_releases_arrow_buffers() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let rows = expected(&frame)?;
    let mut stream = owned_checker(&table, &frame)?;
    let batch = arrow(&rows[..1])?;
    let weak = Arc::downgrade(batch.column(1));
    stream.push_arrow(&batch)?;
    drop(batch);
    assert!(weak.upgrade().is_none());
    let mut moved = stream;
    moved.push_rows(&borrowed(&rows[1..]))?;
    let report = moved.finish()?;
    assert_eq!(report.row_range(), 0..2);
    assert_eq!(report.expected_rows(), 2);
    assert_eq!(report.physical_copies(), 2);
    assert_eq!(report.excess_copies(), 0);
    Ok(())
}

#[test]
fn owned_checker_preserves_missing_conflict_order_and_permanent_failure() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let rows = expected(&frame)?;
    let mut missing = owned_checker(&table, &frame)?;
    missing.push_rows(&borrowed(&rows[..1]))?;
    assert!(missing.finish().is_err());
    let mut conflict = rows.clone();
    conflict[1].1 = "null".into();
    for input in [
        conflict,
        vec![rows[1].clone(), rows[0].clone()],
        vec![rows[0].clone(), rows[0].clone()],
    ] {
        let mut checker = owned_checker(&table, &frame)?;
        assert!(checker.push_rows(&borrowed(&input)).is_err());
        assert!(checker.push_rows(&borrowed(&rows)).is_err());
        assert!(checker.finish().is_err());
    }
    Ok(())
}

#[test]
fn owned_checker_preserves_counts_and_limits_across_moved_batches() -> Result {
    let table = Table::new("db.obs")?;
    let frame = frame(&table)?;
    let mut rows = expected(&frame)?;
    rows[0].2 = 3;
    rows[1].2 = 4;
    let mut checker = owned_checker(&table, &frame)?;
    checker.push_rows(&borrowed(&rows))?;
    let report = checker.finish()?;
    assert_eq!(report.physical_copies(), 7);
    assert_eq!(report.excess_copies(), 5);
    rows[0].2 = u64::MAX;
    let mut checker = owned_checker(&table, &frame)?;
    checker.push_rows(&borrowed(&rows[..1]))?;
    let mut moved = checker;
    assert!(moved.push_rows(&borrowed(&rows[1..])).is_err());
    assert!(moved.finish().is_err());
    let mut rows = expected(&frame)?;
    for row in &mut rows {
        row.1.push_str(&" ".repeat(1024 * 1024 - row.1.len()));
    }
    let mut checker = owned_checker(&table, &frame)?;
    checker.push_rows(&borrowed(&rows[..1]))?;
    let mut moved = checker;
    assert!(moved.push_rows(&borrowed(&rows[1..])).is_err());
    assert!(moved.finish().is_err());
    Ok(())
}
