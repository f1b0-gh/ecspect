use ecspect_core::{
    analytics::observations::{
        ObservationSource, PreparationPlan, StorageLimits,
        query::{Bound, Lookup, Predicate},
        typed::MemberScope,
    },
    observables::extract::ExtractedAtom,
    raw_document::RawDocument,
};
use ecspect_sdk_core::observation_history::{AdmissionRegistry, Candidate, HistoryError};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
#[path = "native_observation_fixtures/query.rs"]
#[allow(dead_code)]
mod fixtures;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const C: MemberScope = MemberScope::Component;
struct Directory(PathBuf);
impl Directory {
    fn new() -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let base = PathBuf::from(std::env::var_os("ECSPECT_TEST_RUN").ok_or("test root absent")?);
        let path = base.join(format!(
            "history-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn trusted_receipt_survives_reopen_and_preserves_exact_numeric_evidence() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let doc = RawDocument::parse(fixtures::PID)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    let record = batch.records().first().ok_or("record absent")?;
    let value = RawDocument::parse(b"9007199254740993")?;
    let atom = ExtractedAtom::Original(value.root());
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "pid",
        &[Predicate::equal(C, "pid", &atom)],
    )?;
    let dir = Directory::new()?;
    let registry = AdmissionRegistry::open(&dir.0)?;
    assert_eq!(registry.publish(&plan, &batch)?.created, 1);
    drop(registry);
    let reopened = AdmissionRegistry::open(&dir.0)?;
    let hit = reopened.verify(
        &plan,
        &lookup,
        Candidate {
            id: record.id(),
            record: record.bytes(),
            matched_copies: 2,
            matched_variants: 1,
        },
    )?;
    assert_eq!(hit.bytes(), record.bytes());
    assert_eq!(hit.id(), record.id());
    assert_eq!(hit.matched_copies(), 2);
    assert!(std::str::from_utf8(hit.bytes())?.contains("9007199254740993.0"));
    let receipt = fs::read(dir.0.join(format!("{}.admission", record.id())))?;
    assert!(receipt.len() < 200);
    assert!(!String::from_utf8(receipt)?.contains("9007199254740993"));
    Ok(())
}

#[test]
fn self_consistent_hash_and_descriptor_do_not_replace_a_trusted_receipt() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let doc = RawDocument::parse(fixtures::PID)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    let r = batch.records().first().ok_or("record absent")?;
    let number = RawDocument::parse(b"9007199254740993")?;
    let value = ExtractedAtom::Original(number.root());
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "pid",
        &[Predicate::equal(C, "pid", &value)],
    )?;
    let dir = Directory::new()?;
    ecspect_sdk_core::descriptor_store::DescriptorRegistry::open(&dir.0)?
        .publish(plan.descriptor())?;
    let registry = AdmissionRegistry::open(&dir.0)?;
    assert!(
        registry
            .verify(
                &plan,
                &lookup,
                Candidate {
                    id: r.id(),
                    record: r.bytes(),
                    matched_copies: 1,
                    matched_variants: 1
                }
            )
            .is_err()
    );
    Ok(())
}

#[test]
fn altered_record_or_identity_and_ambiguous_counts_are_refused() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let doc = RawDocument::parse(fixtures::PID)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    let r = batch.records().first().ok_or("record absent")?;
    let number = RawDocument::parse(b"9007199254740993")?;
    let value = ExtractedAtom::Original(number.root());
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "pid",
        &[Predicate::equal(C, "pid", &value)],
    )?;
    let dir = Directory::new()?;
    let registry = AdmissionRegistry::open(&dir.0)?;
    registry.publish(&plan, &batch)?;
    for (copies, variants) in [(0, 0), (0, 1), (1, 0), (2, 2), (3, 2), (1, 2)] {
        assert!(matches!(
            registry.verify(
                &plan,
                &lookup,
                Candidate {
                    id: r.id(),
                    record: r.bytes(),
                    matched_copies: copies,
                    matched_variants: variants
                }
            ),
            Err(HistoryError::Ambiguous)
        ));
    }
    let altered =
        std::str::from_utf8(r.bytes())?.replace("9007199254740993.0", "9007199254740992.0");
    assert!(
        registry
            .verify(
                &plan,
                &lookup,
                Candidate {
                    id: r.id(),
                    record: altered.as_bytes(),
                    matched_copies: 1,
                    matched_variants: 1
                }
            )
            .is_err()
    );
    for id in ["../bad", "", &"a".repeat(64), &"A".repeat(64)] {
        assert!(
            registry
                .verify(
                    &plan,
                    &lookup,
                    Candidate {
                        id,
                        record: r.bytes(),
                        matched_copies: 1,
                        matched_variants: 1
                    }
                )
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn valid_receipt_cannot_change_query_source_plan_or_numeric_predicate() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let other = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid", "timed"])?;
    let doc = RawDocument::parse(fixtures::PID)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    let r = batch.records().first().ok_or("record absent")?;
    let dir = Directory::new()?;
    let registry = AdmissionRegistry::open(&dir.0)?;
    registry.publish(&plan, &batch)?;
    let number = RawDocument::parse(b"9007199254740992")?;
    let value = ExtractedAtom::Original(number.root());
    let correct = RawDocument::parse(b"9007199254740993")?;
    let correct = ExtractedAtom::Original(correct.root());
    for (tenant, producer, value) in [
        ("tenant", "producer", &value),
        ("foreign", "producer", &correct),
        ("tenant", "foreign", &correct),
    ] {
        let lookup = Lookup::new(
            &plan,
            tenant,
            producer,
            "pid",
            &[Predicate::equal(C, "pid", value)],
        )?;
        assert!(
            registry
                .verify(
                    &plan,
                    &lookup,
                    Candidate {
                        id: r.id(),
                        record: r.bytes(),
                        matched_copies: 1,
                        matched_variants: 1
                    }
                )
                .is_err()
        );
    }
    let lookup = Lookup::new(
        &other,
        "tenant",
        "producer",
        "pid",
        &[Predicate::equal(C, "pid", &value)],
    )?;
    assert!(registry.publish(&other, &batch).is_err());
    assert!(
        registry
            .verify(
                &other,
                &lookup,
                Candidate {
                    id: r.id(),
                    record: r.bytes(),
                    matched_copies: 1,
                    matched_variants: 1
                }
            )
            .is_err()
    );
    Ok(())
}

#[test]
fn range_recheck_requires_both_bounds_on_the_same_original_member() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["risk"])?;
    let lo = RawDocument::parse(b"0")?;
    let hi = RawDocument::parse(b"1")?;
    let lo = ExtractedAtom::Original(lo.root());
    let hi = ExtractedAtom::Original(hi.root());
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "risk",
        &[Predicate::range(
            MemberScope::Context,
            "event.risk_score",
            Some(Bound::inclusive(&lo)),
            Some(Bound::inclusive(&hi)),
        )],
    )?;
    let dir = Directory::new()?;
    let registry = AdmissionRegistry::open(&dir.0)?;
    for (values, expected) in [("[-5,5]", false), ("[-5,0.5,5]", true)] {
        let json = format!(
            r#"{{"event":{{"dataset":"test.raw","action":"observed","risk_score":{values}}}}}"#
        );
        let doc = RawDocument::parse(json.as_bytes())?;
        let batch = plan.prepare(
            &ObservationSource::new("tenant", "producer", values)?,
            &doc,
            StorageLimits::default(),
        )?;
        registry.publish(&plan, &batch)?;
        let r = batch.records().first().ok_or("record absent")?;
        assert_eq!(
            registry
                .verify(
                    &plan,
                    &lookup,
                    Candidate {
                        id: r.id(),
                        record: r.bytes(),
                        matched_copies: 1,
                        matched_variants: 1
                    }
                )
                .is_ok(),
            expected
        );
    }
    Ok(())
}

#[test]
fn compound_recheck_never_joins_different_dns_owners() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
    let doc = RawDocument::parse(fixtures::DNS)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    let name = ExtractedAtom::Text("a".into());
    let wrong = ExtractedAtom::Text("2".into());
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "answer",
        &[
            Predicate::equal(C, "name", &name),
            Predicate::equal(C, "data", &wrong),
        ],
    )?;
    let dir = Directory::new()?;
    let registry = AdmissionRegistry::open(&dir.0)?;
    registry.publish(&plan, &batch)?;
    for r in batch.records() {
        assert!(
            registry
                .verify(
                    &plan,
                    &lookup,
                    Candidate {
                        id: r.id(),
                        record: r.bytes(),
                        matched_copies: 1,
                        matched_variants: 1
                    }
                )
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn historical_glob_checks_original_text_with_unicode_and_newline() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["name"])?;
    let doc=RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"observed"},"dns":{"answers":[{"name":"a\n\u00e9"}]}}"#)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    let r = batch.records().first().ok_or("record absent")?;
    let dir = Directory::new()?;
    let registry = AdmissionRegistry::open(&dir.0)?;
    registry.publish(&plan, &batch)?;
    for (pattern, expected) in [("a?é", true), ("a*", true), ("aé", false)] {
        let lookup = Lookup::new(
            &plan,
            "tenant",
            "producer",
            "name",
            &[Predicate::wildcard(C, "name", pattern)],
        )?;
        assert_eq!(
            registry
                .verify(
                    &plan,
                    &lookup,
                    Candidate {
                        id: r.id(),
                        record: r.bytes(),
                        matched_copies: 1,
                        matched_variants: 1
                    }
                )
                .is_ok(),
            expected
        );
    }
    Ok(())
}

#[test]
fn idempotent_receipts_are_immutable_and_descriptor_loss_refuses_reads() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let doc = RawDocument::parse(fixtures::PID)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    let r = batch.records().first().ok_or("record absent")?;
    let dir = Directory::new()?;
    let registry = AdmissionRegistry::open(&dir.0)?;
    let first = registry.publish(&plan, &batch)?;
    assert_eq!((first.created, first.already_present), (1, 0));
    let again = registry.publish(&plan, &batch)?;
    assert_eq!((again.created, again.already_present), (0, 1));
    let path = dir.0.join(format!("{}.admission", r.id()));
    let original = fs::read(&path)?;
    fs::write(&path, b"corrupt")?;
    assert!(registry.publish(&plan, &batch).is_err());
    assert_eq!(fs::read(&path)?, b"corrupt");
    fs::write(&path, original)?;
    let value = RawDocument::parse(b"9007199254740993")?;
    let atom = ExtractedAtom::Original(value.root());
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "pid",
        &[Predicate::equal(C, "pid", &atom)],
    )?;
    let descriptor = dir
        .0
        .join(format!("{}.json", plan.descriptor().fingerprint()));
    fs::remove_file(descriptor)?;
    assert!(
        registry
            .verify(
                &plan,
                &lookup,
                Candidate {
                    id: r.id(),
                    record: r.bytes(),
                    matched_copies: 1,
                    matched_variants: 1
                }
            )
            .is_err()
    );
    Ok(())
}

#[test]
fn empty_batches_create_no_record_receipts_and_symlinks_are_refused() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let doc = RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"observed"}}"#)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    let dir = Directory::new()?;
    let registry = AdmissionRegistry::open(&dir.0)?;
    let report = registry.publish(&plan, &batch)?;
    assert_eq!((report.created, report.already_present), (0, 0));
    let doc = RawDocument::parse(fixtures::PID)?;
    let batch = plan.prepare(&fixtures::source()?, &doc, StorageLimits::default())?;
    let r = batch.records().first().ok_or("record absent")?;
    let target = dir.0.join("target");
    fs::write(&target, b"unchanged")?;
    std::os::unix::fs::symlink(&target, dir.0.join(format!("{}.admission", r.id())))?;
    assert!(registry.publish(&plan, &batch).is_err());
    assert_eq!(fs::read(&target)?, b"unchanged");
    let link = dir.0.join("root-link");
    std::os::unix::fs::symlink(&dir.0, &link)?;
    assert!(AdmissionRegistry::open(&link).is_err());
    Ok(())
}

#[test]
fn review_candidate_byte_cap_is_checked_before_parsing_and_hashing() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let number = RawDocument::parse(b"42")?;
    let atom = ExtractedAtom::Original(number.root());
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "pid",
        &[Predicate::equal(C, "pid", &atom)],
    )?;
    let large = vec![b'x'; 512 * 1024 + 1];
    assert!(matches!(
        lookup.check_candidate(&plan, &"a".repeat(64), &large),
        Err(ecspect_core::analytics::observations::query::QueryError::Limit(_))
    ));
    let other = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid", "timed"])?;
    assert!(matches!(
        lookup.check_candidate(&other, &"a".repeat(64), b"{}"),
        Err(ecspect_core::analytics::observations::query::QueryError::PreparationMismatch)
    ));
    Ok(())
}

#[test]
fn review_partial_receipt_failure_reconciles_without_replacing_conflicts() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
    let document = RawDocument::parse(fixtures::DNS)?;
    let batch = plan.prepare(&fixtures::source()?, &document, StorageLimits::default())?;
    assert_eq!(batch.records().len(), 2);
    let second = batch.records().get(1).ok_or("second occurrence absent")?;
    let dir = Directory::new()?;
    let registry = AdmissionRegistry::open(&dir.0)?;
    let conflict = dir.0.join(format!("{}.admission", second.id()));
    fs::write(&conflict, b"conflicting authority")?;
    assert!(matches!(
        registry.publish(&plan, &batch),
        Err(HistoryError::ReceiptConflict)
    ));
    assert_eq!(fs::read(&conflict)?, b"conflicting authority");
    let first = batch.records().first().ok_or("first occurrence absent")?;
    let retained = dir.0.join(format!("{}.admission", first.id()));
    let original = fs::read(&retained)?;
    fs::remove_file(conflict)?;
    let retry = registry.publish(&plan, &batch)?;
    assert_eq!((retry.created, retry.already_present), (1, 1));
    assert_eq!(fs::read(retained)?, original);
    let repeated = registry.publish(&plan, &batch)?;
    assert_eq!((repeated.created, repeated.already_present), (0, 2));
    Ok(())
}
