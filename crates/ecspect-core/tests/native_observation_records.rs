use ecspect_core::{
    analytics::observations::{
        ObservationSource, PreparationError, PreparationPlan, StorageLimits,
        typed::{MemberScope, StoredMember},
        values::ValuePlan,
    },
    observables::extract::ExtractedAtom,
    raw_document::RawDocument,
};
use std::error::Error;
#[path = "native_observation_fixtures/records.rs"]
mod fixtures;
use fixtures::{DNS, PID, plans, source};
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

fn key(kind: &str, raw: &[u8]) -> Result<String> {
    let doc = RawDocument::parse(raw)?;
    let atom = ExtractedAtom::Original(doc.root());
    Ok(String::from_utf8(
        ValuePlan::new(kind)?.check(&atom)?.comparison_key()?,
    )?)
}
fn member<'a>(
    members: &'a [StoredMember],
    scope: MemberScope,
    name: &str,
) -> Result<&'a StoredMember> {
    members
        .iter()
        .find(|m| m.scope() == scope && m.name() == name)
        .ok_or_else(|| "member absent".into())
}

#[test]
fn exact_members_are_bound_into_the_immutable_record_identity() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let doc = RawDocument::parse(PID)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let row = &batch.records()[0];
    let item = member(row.members(), MemberScope::Component, "pid")?;
    assert_eq!(item.source_field(), "process.pid");
    assert_eq!(item.path(), "/process/pid");
    assert_eq!((item.source_type(), item.kind()), ("long", "long"));
    assert_eq!(item.key(), key("long", b"9007199254740993")?);
    assert_ne!(item.key(), key("long", b"9007199254740992")?);
    let text = std::str::from_utf8(row.bytes())?;
    assert_eq!(text.matches("9007199254740993.0").count(), 1);
    let body: serde_json::Value = serde_json::from_slice(row.bytes())?;
    assert_eq!(body["format"], "ecspect-native-observation-v2");
    assert_eq!(body["members"][0]["key"], item.key());
    let tampered = text.replace("number", "untrusted");
    assert_ne!(tampered.as_bytes(), row.bytes());
    assert!(row.verify_readback(row.id(), tampered.as_bytes()).is_err());
    assert_eq!(
        (row.definition(), row.alternative(), row.owner()),
        ("pid", 0, "/process")
    );
    Ok(())
}

#[test]
fn composite_members_keep_separate_array_owners_and_paths() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
    let doc = RawDocument::parse(DNS)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    assert_eq!(batch.records().len(), 2);
    for (i, (name, data)) in [("a", "1"), ("b", "2")].into_iter().enumerate() {
        let row = &batch.records()[i];
        assert_eq!(row.members().len(), 2);
        assert_eq!(row.owner(), format!("/dns/answers/{i}"));
        for (component, expected) in [("name", name), ("data", data)] {
            let m = member(row.members(), MemberScope::Component, component)?;
            assert_eq!(m.path(), format!("/dns/answers/{i}/{component}"));
            assert_eq!(m.key(), key("keyword", &serde_json::to_vec(expected)?)?);
        }
    }
    Ok(())
}

#[test]
fn alternatives_optional_components_and_context_remain_distinct() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["endpoint"])?;
    let doc = RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"seen"},"source":{"ip":"192.0.2.1","port":443,"domain":"a.example"},"destination":{"ip":"192.0.2.2","domain":"not-declared"}}"#)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    assert_eq!(batch.records().len(), 2);
    let a = &batch.records()[0];
    let b = &batch.records()[1];
    assert_eq!((a.alternative(), b.alternative()), (0, 1));
    assert_eq!((a.members().len(), b.members().len()), (3, 1));
    assert_eq!(
        member(a.members(), MemberScope::Component, "port")?.kind(),
        "long"
    );
    let context = member(a.members(), MemberScope::Context, "source.domain")?;
    assert_eq!(context.source_field(), "source.domain");
    assert_eq!(context.path(), "/source/domain");
    assert!(member(a.members(), MemberScope::Component, "source.domain").is_err());
    assert!(member(b.members(), MemberScope::Context, "source.domain").is_err());
    assert_eq!(b.members()[0].source_field(), "destination.ip");
    Ok(())
}

#[test]
fn header_projection_indexes_its_projected_ip_not_the_source_keyword() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["origin"])?;
    let doc = RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"seen","original":"X-Originating-IP: [192.0.2.1]\r\n"}}"#)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    assert_eq!(batch.records().len(), 1);
    let m = &batch.records()[0].members()[0];
    assert_eq!((m.source_type(), m.kind()), ("keyword", "ip"));
    assert_eq!(m.source_field(), "event.original");
    assert_eq!(m.key(), key("ip", br#""::ffff:c000:201""#)?);
    Ok(())
}

#[test]
fn index_conversion_failure_refuses_the_whole_batch_with_its_cause() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid", "timed"])?;
    let doc = RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"seen","id":"e"},"process":{"pid":42,"start":"2026-11-23T10:00:00.000000001Z"}}"#)?;
    let error = plan
        .prepare(&source()?, &doc, StorageLimits::default())
        .err()
        .ok_or("precision lost")?;
    match &error {
        PreparationError::TypedValue {
            observable,
            member,
            path,
            ..
        } => {
            assert_eq!(observable, "timed");
            assert_eq!(member, "process.start");
            assert_eq!(path, "/process/start");
        }
        _ => return Err(format!("unexpected error: {error}").into()),
    }
    assert!(error.source().is_some());
    let good = RawDocument::parse(br#"{"event":{"dataset":"test.raw","action":"seen","id":"e"},"process":{"pid":42,"start":"2026-11-23T10:00:00.001Z"}}"#)?;
    assert_eq!(
        plan.prepare(&source()?, &good, StorageLimits::default())?
            .records()
            .len(),
        2
    );
    Ok(())
}

#[test]
fn typed_record_budgets_include_keys_and_refuse_partial_output() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["answer"])?;
    let doc = RawDocument::parse(DNS)?;
    let batch = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    let exact = StorageLimits {
        total_bytes: batch.encoded_bytes(),
        record_bytes: batch
            .records()
            .iter()
            .map(|r| r.bytes().len())
            .max()
            .ok_or("no rows")?,
        ..Default::default()
    };
    assert_eq!(
        plan.prepare(&source()?, &doc, exact)?.encoded_bytes(),
        batch.encoded_bytes()
    );
    for limits in [
        StorageLimits {
            total_bytes: exact.total_bytes - 1,
            ..exact
        },
        StorageLimits {
            record_bytes: exact.record_bytes - 1,
            ..exact
        },
        StorageLimits {
            total_bytes: 0,
            ..exact
        },
    ] {
        assert!(matches!(
            plan.prepare(&source()?, &doc, limits),
            Err(PreparationError::Limit(_))
        ));
    }
    Ok(())
}

#[test]
fn prepared_index_outlives_input_and_keeps_replay_and_source_boundaries() -> Result {
    let p = plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    assert!(PreparationPlan::new(&p.dataset, &p.foreign, "raw", &["pid"]).is_err());
    let batch = {
        let doc = RawDocument::parse(PID)?;
        plan.prepare(&source()?, &doc, StorageLimits::default())?
    };
    let doc = RawDocument::parse(PID)?;
    let replay = plan.prepare(&source()?, &doc, StorageLimits::default())?;
    assert_eq!(batch.records()[0].id(), replay.records()[0].id());
    assert_eq!(batch.records()[0].members(), replay.records()[0].members());
    for s in [
        ObservationSource::new("other", "producer", "offset-42")?,
        ObservationSource::new("tenant", "other", "offset-42")?,
        ObservationSource::new("tenant", "producer", "offset-43")?,
    ] {
        let other = plan.prepare(&s, &doc, StorageLimits::default())?;
        assert_ne!(batch.records()[0].id(), other.records()[0].id());
        assert_eq!(batch.records()[0].members(), other.records()[0].members());
    }
    Ok(())
}
