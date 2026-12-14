#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::SourceOwnedRecordPlan,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
fn native() -> Result<ValidationPlan, Error> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/findings/finding".into(),
            activity: "open".into(),
            profiles: vec![
                "profiles/findings/event_aggregation".into(),
                "profiles/findings/original_size_primary".into(),
            ],
        },
    )
}
fn fixture(s: &str) -> Result<Value, Error> {
    Ok(serde_json::from_str(s)?)
}
#[test]
fn six_distinct_attack_owners_are_admitted_by_the_existing_native_model() -> Result<(), Error> {
    let native = native()?;
    for (name, text) in [
        (
            "context",
            include_str!("../../../fixtures/conversion/attack-owners/context.json"),
        ),
        (
            "event",
            include_str!("../../../fixtures/conversion/attack-owners/after-event.json"),
        ),
        (
            "finding",
            include_str!("../../../fixtures/conversion/attack-owners/after-finding.json"),
        ),
        (
            "all",
            include_str!("../../../fixtures/conversion/attack-owners/expected.json"),
        ),
    ] {
        let report = native.validate_raw(text.as_bytes())?;
        assert!(report.structure_valid(), "{name}: {report:?}");
    }
    let expected = fixture(include_str!(
        "../../../fixtures/conversion/attack-owners/expected.json"
    ))?;
    for pointer in [
        "/ecspect/target/event/attack_refs/0",
        "/ecspect/target/finding/attack_refs/0",
        "/threat/indicator/0/ecspect/indicator/attack_refs/0",
        "/threat/indicator/1/ecspect/indicator/attack_refs/0",
        "/event/ecspect/related_event/0/attack_refs/0",
        "/event/ecspect/related_event/1/attack_refs/0",
    ] {
        let mut wrong = expected.clone();
        *wrong
            .pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid("fixture reference missing".into()))? =
            json!("/event/ecspect/attacks/99");
        assert!(
            !native
                .validate_raw(&serde_json::to_vec(&wrong)?)?
                .structure_valid(),
            "dangling owner {pointer}"
        );
    }
    Ok(())
}
#[test]
fn finding_attacks_append_without_claiming_the_event_owned_occurrence() -> Result<(), Error> {
    let native = native()?;
    let mut reference = fixture(include_str!(
        "../../../fixtures/conversion/attack-export/source-reference.json"
    ))?;
    reference["dictionary"] = json!({"types":{"attributes":{"url_t":fixture(include_str!("../../../fixtures/conversion/attack-export/url-type.json"))?}}});
    let declaration = fixture(include_str!(
        "../../../fixtures/conversion/attack-export/declaration.json"
    ))?;
    let event_spec = &declaration["source_owned_groups"][0]["records"];
    let mut finding_spec = event_spec.clone();
    finding_spec["event_reference"] = json!("ecspect.target.finding.attack_refs");
    finding_spec["event_binding"] = json!("finding_attack_occurrences");
    let event = SourceOwnedRecordPlan::compile(event_spec, &reference, &native)?;
    let finding = SourceOwnedRecordPlan::compile(&finding_spec, &reference, &native)?;
    let raw = RawDocument::parse(br#"[{"tactic":{"uid":"TA0001"}}]"#)?;
    let context = RawDocument::parse(include_bytes!(
        "../../../fixtures/conversion/attack-owners/context.json"
    ))?;
    let first = event
        .project(raw.root(), &context)
        .map_err(|r| Error::Invalid(format!("event construction: {r:?}")))?;
    assert_eq!(
        fixture(&first.candidate)?,
        fixture(include_str!(
            "../../../fixtures/conversion/attack-owners/after-event.json"
        ))?
    );
    let original = RawDocument::parse(first.candidate.as_bytes())?;
    let second = finding.project(raw.root(), &original);
    assert!(
        second.is_ok(),
        "finding append must preserve the independently event-owned attack: {second:?}"
    );
    let second = second.map_err(|r| Error::Invalid(format!("finding construction: {r:?}")))?;
    assert_eq!(
        fixture(&second.candidate)?,
        fixture(include_str!(
            "../../../fixtures/conversion/attack-owners/after-finding.json"
        ))?
    );
    let replay = RawDocument::parse(second.candidate.as_bytes())?;
    assert_eq!(
        finding
            .project(raw.root(), &replay)
            .map_err(|r| Error::Invalid(format!("finding replay: {r:?}")))?
            .candidate,
        second.candidate
    );
    assert_eq!(
        event
            .project(raw.root(), &replay)
            .map_err(|r| Error::Invalid(format!("event replay: {r:?}")))?
            .candidate,
        second.candidate
    );
    for reference in [
        json!([]),
        json!(["/event/ecspect/attacks/99"]),
        json!(["/entity"]),
    ] {
        let mut wrong = fixture(include_str!(
            "../../../fixtures/conversion/attack-owners/after-event.json"
        ))?;
        wrong["ecspect"]["target"]["event"]["attack_refs"] = reference;
        let encoded = serde_json::to_vec(&wrong)?;
        let wrong = RawDocument::parse(&encoded)?;
        assert!(
            finding.project(raw.root(), &wrong).is_err(),
            "invalid prior owner must refuse atomically"
        );
    }
    let mut spoof = fixture(include_str!(
        "../../../fixtures/conversion/attack-owners/after-event.json"
    ))?;
    spoof["ecspect"]["target"]["event"]["attack_refs"] = json!([]);
    spoof["fake_refs"] = json!(["/event/ecspect/attacks/0"]);
    let encoded = serde_json::to_vec(&spoof)?;
    let spoof = RawDocument::parse(&encoded)?;
    assert!(
        finding.project(raw.root(), &spoof).is_err(),
        "an undeclared reference cannot claim an orphan"
    );
    let mut duplicated = fixture(include_str!(
        "../../../fixtures/conversion/attack-owners/after-finding.json"
    ))?;
    duplicated["ecspect"]["target"]["finding"]["attack_refs"] =
        json!(["/event/ecspect/attacks/1", "/event/ecspect/attacks/1"]);
    let encoded = serde_json::to_vec(&duplicated)?;
    let duplicated = RawDocument::parse(&encoded)?;
    let two = RawDocument::parse(br#"[{"tactic":{"uid":"TA0001"}},{"tactic":{"uid":"TA0001"}}]"#)?;
    assert!(
        finding.project(two.root(), &duplicated).is_err(),
        "two source occurrences cannot reuse one original target"
    );
    let mut full = fixture(include_str!(
        "../../../fixtures/conversion/attack-owners/after-event.json"
    ))?;
    full["event"]["ecspect"]["attacks"] = Value::Array(vec![
        json!({"tactic":{"id_ref":"/threat/tactic/id/0"}});
        4096
    ]);
    full["ecspect"]["target"]["event"]["attack_refs"] = Value::Array(
        (0..4096)
            .map(|i| json!(format!("/event/ecspect/attacks/{i}")))
            .collect(),
    );
    let encoded = serde_json::to_vec(&full)?;
    let full = RawDocument::parse(&encoded)?;
    assert!(
        matches!(
            finding.project(raw.root(), &full),
            Err(ecspect_core::conversion::Refusal::OutputLimit)
        ),
        "shared pool bound applies across owners"
    );
    Ok(())
}
