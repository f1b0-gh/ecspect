use ecspect_core::{
    analytics::observations::{
        ObservationSource, PreparationPlan, StorageLimits,
        query::{Bound, Lookup, Predicate, QueryError},
        typed::MemberScope,
    },
    observables::extract::ExtractedAtom,
    raw_document::RawDocument,
};
#[path = "native_observation_fixtures/query.rs"]
mod fixtures;
use fixtures::{DNS, PID, plans, source};
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const C: MemberScope = MemberScope::Component;
const X: MemberScope = MemberScope::Context;

#[test]
fn equality_and_ranges_preserve_large_integer_precision() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let doc = RawDocument::parse(PID)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let exact = RawDocument::parse(b"9007199254740993")?;
    let rounded = RawDocument::parse(b"9007199254740992")?;
    let next = RawDocument::parse(b"9007199254740994")?;
    let a = ExtractedAtom::Original(exact.root());
    let b = ExtractedAtom::Original(rounded.root());
    let c = ExtractedAtom::Original(next.root());
    for (atom, expected) in [(&a, 1), (&b, 0)] {
        let query = Lookup::new(
            &plan,
            "tenant",
            "producer",
            "pid",
            &[Predicate::equal(C, "pid", atom)],
        )?;
        assert_eq!(query.matching(&batch)?.len(), expected);
    }
    for (lower, upper, expected) in [
        (Bound::exclusive(&b), Bound::exclusive(&c), 1),
        (Bound::inclusive(&a), Bound::inclusive(&a), 1),
        (Bound::exclusive(&b), Bound::inclusive(&b), 0),
    ] {
        let query = Lookup::new(
            &plan,
            "tenant",
            "producer",
            "pid",
            &[Predicate::range(C, "pid", Some(lower), Some(upper))],
        );
        if expected == 0 {
            assert!(query.is_err());
        } else {
            assert_eq!(query?.matching(&batch)?.len(), expected);
        }
    }
    let query = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "pid",
        &[Predicate::range(C, "pid", None, Some(Bound::exclusive(&a)))],
    )?;
    assert!(query.matching(&batch)?.is_empty());
    Ok(())
}

#[test]
fn composite_predicates_cannot_join_different_array_occurrences() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
    let doc = RawDocument::parse(DNS)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let name = ExtractedAtom::Text("a".into());
    let wrong = ExtractedAtom::Text("2".into());
    let right = ExtractedAtom::Text("1".into());
    for (data, expected) in [(&wrong, 0), (&right, 1)] {
        let query = Lookup::new(
            &plan,
            "tenant",
            "producer",
            "answer",
            &[
                Predicate::equal(C, "name", &name),
                Predicate::equal(C, "data", data),
            ],
        )?;
        let rows = query.matching(&batch)?;
        assert_eq!(rows.len(), expected);
        if let Some(row) = rows.first() {
            assert_eq!(row.owner(), "/dns/answers/0");
        }
    }
    Ok(())
}

#[test]
fn endpoint_context_and_optional_components_stay_with_their_alternative() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["endpoint"])?;
    let doc = RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"seen"},"source":{"ip":"192.0.2.1","port":443,"domain":"a"},"destination":{"ip":"192.0.2.1"}}"#)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let ip = ExtractedAtom::Text("::ffff:c000:201".into());
    let context = ExtractedAtom::Text("a".into());
    let port = RawDocument::parse(b"443")?;
    let port = ExtractedAtom::Original(port.root());
    let query = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "endpoint",
        &[Predicate::equal(C, "ip", &ip)],
    )?;
    assert_eq!(query.matching(&batch)?.len(), 2);
    for extra in [
        Predicate::equal(X, "source.domain", &context),
        Predicate::equal(C, "port", &port),
    ] {
        let query = Lookup::new(
            &plan,
            "tenant",
            "producer",
            "endpoint",
            &[Predicate::equal(C, "ip", &ip), extra],
        )?;
        let rows = query.matching(&batch)?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].alternative(), 0);
    }
    assert!(
        Lookup::new(
            &plan,
            "tenant",
            "producer",
            "endpoint",
            &[Predicate::equal(X, "destination.domain", &context)]
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn scope_and_preparation_identity_are_checked_before_matching() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let doc = RawDocument::parse(PID)?;
    let atom = ExtractedAtom::Text("*".into());
    assert!(
        Lookup::new(
            &plan,
            "tenant",
            "producer",
            "pid",
            &[Predicate::equal(C, "pid", &atom)]
        )
        .is_err()
    );
    let value = RawDocument::parse(b"9007199254740993")?;
    let atom = ExtractedAtom::Original(value.root());
    let query = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "pid",
        &[Predicate::equal(C, "pid", &atom)],
    )?;
    for s in [
        ObservationSource::new("other", "producer", "offset-42")?,
        ObservationSource::new("tenant", "other", "offset-42")?,
    ] {
        assert!(
            query
                .matching(&plan.prepare(&s, &doc, StorageLimits::default())?)?
                .is_empty()
        );
    }
    let another = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid", "answer"])?;
    let batch = another.prepare(&source()?, &doc, StorageLimits::default())?;
    assert!(matches!(
        query.matching(&batch),
        Err(QueryError::PreparationMismatch)
    ));
    assert!(PreparationPlan::new(&p.dataset, &p.foreign, "raw", &["pid"]).is_err());
    Ok(())
}

#[test]
fn wildcard_is_explicit_case_sensitive_unicode_and_escaped() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["name"])?;
    let doc = RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"seen"},"dns":{"answers":[{"name":"a*b"},{"name":"a[0]"},{"name":"ABC"},{"name":"\u03bb"},{"name":"\n"},{"name":""}]}}"#)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    for (pattern, count) in [
        ("a*", 2),
        (r"a\*b", 1),
        ("a[0]", 1),
        ("abc", 0),
        ("?", 2),
        ("", 1),
        ("*", 6),
    ] {
        let query = Lookup::new(
            &plan,
            "tenant",
            "producer",
            "name",
            &[Predicate::wildcard(C, "name", pattern)],
        )?;
        assert_eq!(query.matching(&batch)?.len(), count, "{pattern}");
    }
    let literal = ExtractedAtom::Text("a*".into());
    let query = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "name",
        &[Predicate::equal(C, "name", &literal)],
    )?;
    assert!(query.matching(&batch)?.is_empty());
    Ok(())
}

#[test]
fn decimal_and_date_ranges_use_native_exact_values() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["risk", "timed"])?;
    let doc = RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"seen","risk_score":1e400},"process":{"pid":42,"start":"1970-01-01T01:00:00.001+01:00"}}"#)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let lo = RawDocument::parse(b"1e399")?;
    let hi = RawDocument::parse(b"1e401")?;
    let lo = ExtractedAtom::Original(lo.root());
    let hi = ExtractedAtom::Original(hi.root());
    let query = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "risk",
        &[Predicate::range(
            X,
            "event.risk_score",
            Some(Bound::exclusive(&lo)),
            Some(Bound::exclusive(&hi)),
        )],
    )?;
    assert_eq!(query.matching(&batch)?.len(), 1);
    let epoch = RawDocument::parse(b"1")?;
    let epoch = ExtractedAtom::Original(epoch.root());
    let query = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "timed",
        &[Predicate::range(
            X,
            "process.start",
            Some(Bound::inclusive(&epoch)),
            Some(Bound::inclusive(&epoch)),
        )],
    )?;
    assert_eq!(query.matching(&batch)?.len(), 1);
    Ok(())
}

#[test]
fn invalid_unbounded_and_oversized_queries_are_refused_at_construction() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["name", "pid", "endpoint"])?;
    let atom = ExtractedAtom::Text("a".into());
    for (tenant, producer, definition, predicates) in [
        (
            "",
            "producer",
            "name",
            vec![Predicate::equal(C, "name", &atom)],
        ),
        (
            "tenant",
            "",
            "name",
            vec![Predicate::equal(C, "name", &atom)],
        ),
        (
            "tenant",
            "producer",
            "answer",
            vec![Predicate::equal(C, "name", &atom)],
        ),
        ("tenant", "producer", "name", vec![]),
        (
            "tenant",
            "producer",
            "name",
            vec![Predicate::equal(C, "name", &atom); 33],
        ),
        (
            "tenant",
            "producer",
            "name",
            vec![Predicate::equal(C, "absent", &atom)],
        ),
        (
            "tenant",
            "producer",
            "name",
            vec![Predicate::equal(X, "name", &atom)],
        ),
        (
            "tenant",
            "producer",
            "name",
            vec![Predicate::range(C, "name", None, None)],
        ),
        (
            "tenant",
            "producer",
            "name",
            vec![Predicate::range(
                C,
                "name",
                Some(Bound::inclusive(&atom)),
                None,
            )],
        ),
        (
            "tenant",
            "producer",
            "name",
            vec![Predicate::wildcard(C, "name", "bad\\")],
        ),
        (
            "tenant",
            "producer",
            "pid",
            vec![Predicate::wildcard(C, "pid", "*")],
        ),
    ] {
        assert!(Lookup::new(&plan, tenant, producer, definition, &predicates).is_err());
    }
    let too_long = "a".repeat(4097);
    assert!(
        Lookup::new(
            &plan,
            "tenant",
            "producer",
            "name",
            &[Predicate::wildcard(C, "name", &too_long)]
        )
        .is_err()
    );
    let limit = "a".repeat(4096);
    Lookup::new(
        &plan,
        "tenant",
        "producer",
        "name",
        &[Predicate::wildcard(C, "name", &limit)],
    )?;
    let huge = ExtractedAtom::Text("\0".repeat(32_000));
    assert!(matches!(
        Lookup::new(
            &plan,
            "tenant",
            "producer",
            "name",
            &[Predicate::equal(C, "name", &huge); 32]
        ),
        Err(QueryError::Limit(_))
    ));
    Ok(())
}
