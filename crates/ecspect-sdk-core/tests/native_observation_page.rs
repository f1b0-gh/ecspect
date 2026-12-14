#![cfg(feature = "analytics")]
use arrow_array::{ArrayRef, RecordBatch, StringArray, UInt64Array};
use arrow_schema::{DataType, Field, Schema};
use ecspect_core::{
    analytics::observations::{
        ObservationSource, PreparationPlan, StorageLimits,
        query::{Lookup, Predicate},
        typed::MemberScope,
    },
    observables::extract::ExtractedAtom,
    raw_document::RawDocument,
};
use ecspect_sdk_core::{
    observable_sql::search::{SearchWindow, arrow::ReadError},
    observation_history::{AdmissionRegistry, HistoryError},
};
use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
#[path = "native_observation_fixtures/query.rs"]
#[allow(dead_code)]
mod fixtures;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Clone)]
struct Row {
    id: String,
    record: String,
    copies: u64,
    variants: u64,
}
struct Directory(PathBuf);
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn run(
    f: impl FnOnce(
        &PreparationPlan<'_>,
        &Lookup<'_, '_>,
        &AdmissionRegistry,
        &[Row],
        &Directory,
    ) -> Result,
) -> Result {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let root = PathBuf::from(std::env::var_os("ECSPECT_TEST_RUN").ok_or("test root absent")?).join(
        format!(
            "page-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ),
    );
    fs::create_dir(&root)?;
    let dir = Directory(root);
    let registry = AdmissionRegistry::open(&dir.0)?;
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let doc = RawDocument::parse(fixtures::PID)?;
    let mut rows = Vec::new();
    for occurrence in ["first", "second", "third"] {
        let batch = plan.prepare(
            &ObservationSource::new("tenant", "producer", occurrence)?,
            &doc,
            StorageLimits::default(),
        )?;
        registry.publish(&plan, &batch)?;
        let record = batch.records().first().ok_or("record absent")?;
        rows.push(Row {
            id: record.id().into(),
            record: std::str::from_utf8(record.bytes())?.into(),
            copies: u64::MAX,
            variants: 1,
        });
    }
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    let number = RawDocument::parse(b"9007199254740993")?;
    let atom = ExtractedAtom::Original(number.root());
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "pid",
        &[Predicate::equal(MemberScope::Component, "pid", &atom)],
    )?;
    f(&plan, &lookup, &registry, &rows, &dir)
}
fn batch(rows: &[Row]) -> Result<RecordBatch> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Utf8, false),
        Field::new("representative_record", DataType::Utf8, false),
        Field::new("matched_copies", DataType::UInt64, false),
        Field::new("matched_variants", DataType::UInt64, false),
    ]));
    Ok(RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| r.id.as_str()),
            )),
            Arc::new(StringArray::from_iter_values(
                rows.iter().map(|r| r.record.as_str()),
            )),
            Arc::new(UInt64Array::from_iter_values(rows.iter().map(|r| r.copies))),
            Arc::new(UInt64Array::from_iter_values(
                rows.iter().map(|r| r.variants),
            )),
        ],
    )?)
}

#[test]
fn complete_window_preserves_original_numbers_and_advances_from_last_visible_id() -> Result {
    run(|plan, lookup, registry, rows, _| {
        let batches = [batch(&rows[..1])?, batch(&[])?, batch(&rows[1..])?];
        let page = SearchWindow::new(2, None)?.admit_arrow(plan, lookup, registry, &batches)?;
        assert_eq!(page.hits().len(), 2);
        assert_eq!(page.hits()[0].bytes(), rows[0].record.as_bytes());
        assert!(std::str::from_utf8(page.hits()[0].bytes())?.contains("9007199254740993.0"));
        assert_eq!(page.hits()[0].matched_copies(), u64::MAX);
        assert_eq!(page.next_after(), Some(rows[1].id.as_str()));
        let tail = [batch(&rows[2..])?];
        let next =
            SearchWindow::new(2, page.next_after())?.admit_arrow(plan, lookup, registry, &tail)?;
        assert_eq!(next.hits().len(), 1);
        assert_eq!(next.hits()[0].id(), rows[2].id);
        assert_eq!(next.next_after(), None);
        Ok(())
    })
}

#[test]
fn empty_results_require_a_valid_schema_and_return_no_cursor() -> Result {
    run(|plan, lookup, registry, _, _| {
        let batches = [batch(&[])?];
        let window = SearchWindow::new(1, None)?;
        let page = window.admit_arrow(plan, lookup, registry, &batches)?;
        assert!(page.hits().is_empty());
        assert_eq!(page.next_after(), None);
        assert!(matches!(
            window.admit_arrow(plan, lookup, registry, &[]),
            Err(ReadError::Shape(_))
        ));
        Ok(())
    })
}

#[test]
fn missing_receipt_or_conflict_in_the_sentinel_rejects_the_whole_page() -> Result {
    run(|plan, lookup, registry, rows, dir| {
        let window = SearchWindow::new(2, None)?;
        let mut changed = rows.to_vec();
        changed[2].variants = 2;
        assert!(matches!(
            window.admit_arrow(plan, lookup, registry, &[batch(&changed)?]),
            Err(ReadError::History(HistoryError::Ambiguous))
        ));
        fs::remove_file(dir.0.join(format!("{}.admission", rows[2].id)))?;
        assert!(matches!(
            window.admit_arrow(plan, lookup, registry, &[batch(rows)?]),
            Err(ReadError::History(HistoryError::Io(_)))
        ));
        Ok(())
    })
}

#[test]
fn malformed_shapes_nulls_and_empty_trailing_batches_are_refused() -> Result {
    run(|plan, lookup, registry, rows, _| {
        let good = batch(&rows[..1])?;
        let window = SearchWindow::new(2, None)?;
        for index in 0..4 {
            let mut fields = good
                .schema()
                .fields()
                .iter()
                .map(|f| f.as_ref().clone())
                .collect::<Vec<_>>();
            fields[index] = Field::new("wrong", fields[index].data_type().clone(), true);
            let bad = RecordBatch::try_new(Arc::new(Schema::new(fields)), good.columns().to_vec())?;
            assert!(matches!(
                window.admit_arrow(plan, lookup, registry, &[good.clone(), bad.slice(0, 0)]),
                Err(ReadError::Shape(_))
            ));
            let mut fields = good
                .schema()
                .fields()
                .iter()
                .map(|f| f.as_ref().clone())
                .collect::<Vec<_>>();
            fields[index] = fields[index].clone().with_nullable(true);
            let mut arrays = good.columns().to_vec();
            arrays[index] = if index < 2 {
                Arc::new(StringArray::from(vec![None::<&str>])) as ArrayRef
            } else {
                Arc::new(UInt64Array::from(vec![None::<u64>])) as ArrayRef
            };
            let bad = RecordBatch::try_new(Arc::new(Schema::new(fields)), arrays)?;
            assert!(matches!(
                window.admit_arrow(plan, lookup, registry, &[bad]),
                Err(ReadError::Shape(_))
            ));
        }
        let mut fields = good
            .schema()
            .fields()
            .iter()
            .map(|f| f.as_ref().clone())
            .collect::<Vec<_>>();
        fields[2] = Field::new("matched_copies", DataType::Utf8, false);
        let mut arrays = good.columns().to_vec();
        arrays[2] = Arc::new(StringArray::from(vec!["1"]));
        let bad = RecordBatch::try_new(Arc::new(Schema::new(fields)), arrays)?;
        assert!(matches!(
            window.admit_arrow(plan, lookup, registry, &[bad]),
            Err(ReadError::Shape(_))
        ));
        Ok(())
    })
}

#[test]
fn ordering_duplicates_invalid_ids_and_rows_before_the_window_are_refused() -> Result {
    run(|plan, lookup, registry, rows, _| {
        let window = SearchWindow::new(3, None)?;
        let reversed = [rows[1].clone(), rows[0].clone()];
        let repeated = [rows[0].clone(), rows[0].clone()];
        for invalid in [&reversed[..], &repeated[..]] {
            assert!(matches!(
                window.admit_arrow(plan, lookup, registry, &[batch(invalid)?]),
                Err(ReadError::Shape(_))
            ));
        }
        let after = SearchWindow::new(3, Some(&rows[1].id))?;
        assert!(matches!(
            after.admit_arrow(plan, lookup, registry, &[batch(&rows[..2])?]),
            Err(ReadError::Shape(_))
        ));
        let mut invalid = rows[..1].to_vec();
        invalid[0].id = "../foreign".into();
        assert!(matches!(
            window.admit_arrow(plan, lookup, registry, &[batch(&invalid)?]),
            Err(ReadError::Shape(_))
        ));
        Ok(())
    })
}

#[test]
fn row_batch_record_and_total_text_limits_fail_before_admission_io() -> Result {
    run(|plan, lookup, registry, rows, _| {
        assert!(matches!(
            SearchWindow::new(1, None)?.admit_arrow(plan, lookup, registry, &[batch(rows)?]),
            Err(ReadError::Limit(_))
        ));
        let window = SearchWindow::new(1000, None)?;
        assert!(matches!(
            window.admit_arrow(plan, lookup, registry, &vec![batch(&[])?; 257]),
            Err(ReadError::Limit(_))
        ));
        let mut large = rows[..1].to_vec();
        large[0].record = "x".repeat(524_289);
        assert!(matches!(
            window.admit_arrow(plan, lookup, registry, &[batch(&large)?]),
            Err(ReadError::Limit(_))
        ));
        let many = (0..65)
            .map(|i| Row {
                id: format!("{i:064x}"),
                record: "x".repeat(524_288),
                copies: 1,
                variants: 1,
            })
            .collect::<Vec<_>>();
        assert!(matches!(
            window.admit_arrow(plan, lookup, registry, &[batch(&many)?]),
            Err(ReadError::Limit(_))
        ));
        Ok(())
    })
}

#[test]
fn altered_bytes_zero_copies_and_wrong_query_scope_never_become_hits() -> Result {
    run(|plan, lookup, registry, rows, _| {
        let window = SearchWindow::new(3, None)?;
        let mut zero = rows[..1].to_vec();
        zero[0].copies = 0;
        assert!(matches!(
            window.admit_arrow(plan, lookup, registry, &[batch(&zero)?]),
            Err(ReadError::History(HistoryError::Ambiguous))
        ));
        let mut changed = rows[..1].to_vec();
        changed[0].record = changed[0]
            .record
            .replace("9007199254740993.0", "9007199254740992.0");
        assert!(matches!(
            window.admit_arrow(plan, lookup, registry, &[batch(&changed)?]),
            Err(ReadError::History(_))
        ));
        let number = RawDocument::parse(b"9007199254740993")?;
        let atom = ExtractedAtom::Original(number.root());
        let foreign = Lookup::new(
            plan,
            "foreign",
            "producer",
            "pid",
            &[Predicate::equal(MemberScope::Component, "pid", &atom)],
        )?;
        assert!(matches!(
            window.admit_arrow(plan, &foreign, registry, &[batch(rows)?]),
            Err(ReadError::History(HistoryError::CandidateMismatch))
        ));
        Ok(())
    })
}
