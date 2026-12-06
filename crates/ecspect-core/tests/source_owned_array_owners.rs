#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::SourceOwnedRecordPlan,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
fn fixture(s: &str) -> Result<Value, Error> {
    Ok(serde_json::from_str(s)?)
}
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
fn declarations() -> Result<(Value, Value), Error> {
    let mut reference = fixture(include_str!(
        "../../../fixtures/conversion/attack-export/source-reference.json"
    ))?;
    reference["dictionary"] = json!({"types":{"attributes":{"url_t":fixture(include_str!("../../../fixtures/conversion/attack-export/url-type.json"))?}}});
    let declaration = fixture(include_str!(
        "../../../fixtures/conversion/attack-export/declaration.json"
    ))?;
    Ok((
        reference,
        declaration["source_owned_groups"][0]["records"].clone(),
    ))
}
#[test]
fn explicit_array_owner_preserves_siblings_and_replays_only_its_occurrences() -> Result<(), Error> {
    let native = native()?;
    let (reference, event_spec) = declarations()?;
    let mut indicator_spec = event_spec.clone();
    indicator_spec["event_reference"] = json!("threat.indicator.ecspect.indicator.attack_refs");
    indicator_spec["event_binding"] = json!("indicator_attack_occurrences");
    let mut related_spec = event_spec.clone();
    related_spec["event_reference"] = json!("event.ecspect.related_event.attack_refs");
    related_spec["event_binding"] = json!("related_event_attacks");
    let indicator = SourceOwnedRecordPlan::compile_for_owner(
        &indicator_spec,
        &reference,
        &native,
        "threat.indicator",
    )?;
    let related = SourceOwnedRecordPlan::compile_for_owner(
        &related_spec,
        &reference,
        &native,
        "event.ecspect.related_event",
    )?;
    let context = include_str!("../../../fixtures/conversion/attack-owners/after-finding.json");
    let source = fixture(include_str!(
        "../../../fixtures/conversion/attack-owners/source.json"
    ))?;
    let mut current = context.to_owned();
    // Caller supplies explicit associations. This low-level test does not infer identity.
    let cases = [
        (&indicator, "/osint/0/attacks", "/threat/indicator/1"),
        (&indicator, "/osint/1/attacks", "/threat/indicator/0"),
        (
            &related,
            "/finding_info/related_events/0/attacks",
            "/event/ecspect/related_event/1",
        ),
        (
            &related,
            "/finding_info/related_events/1/attacks",
            "/event/ecspect/related_event/0",
        ),
    ];
    for (plan, source_path, owner) in &cases {
        let raw = serde_json::to_vec(
            source
                .pointer(source_path)
                .ok_or_else(|| Error::Invalid("source fixture missing".into()))?,
        )?;
        let raw = RawDocument::parse(&raw)?;
        let before = RawDocument::parse(current.as_bytes())?;
        assert!(
            plan.project(raw.root(), &before).is_err(),
            "configured owner requires explicit occurrence"
        );
        let result = plan.project_for_owner(raw.root(), &before, owner);
        assert!(
            result.is_ok(),
            "explicit original owner {owner}: {result:?}"
        );
        current = result
            .map_err(|e| Error::Invalid(format!("owner append: {e:?}")))?
            .candidate;
    }
    assert_eq!(
        fixture(&current)?,
        fixture(include_str!(
            "../../../fixtures/conversion/attack-owners/expected.json"
        ))?
    );
    let completed = RawDocument::parse(current.as_bytes())?;
    for (plan, source_path, owner) in &cases {
        let raw = serde_json::to_vec(
            source
                .pointer(source_path)
                .ok_or_else(|| Error::Invalid("source fixture missing".into()))?,
        )?;
        let raw = RawDocument::parse(&raw)?;
        assert_eq!(
            plan.project_for_owner(raw.root(), &completed, owner)
                .map_err(|e| Error::Invalid(format!("owner replay: {e:?}")))?
                .candidate,
            current
        );
    }
    let one = RawDocument::parse(br#"[{"tactic":{"uid":"TA0002"}}]"#)?;
    for wrong in [
        "",
        "/",
        "/threat/indicator",
        "/threat/indicator/01",
        "/threat/indicator/9",
        "/threat/indicator/1/id",
        "/event/ecspect/related_event/1",
        "/entity",
    ] {
        assert!(
            indicator
                .project_for_owner(one.root(), &completed, wrong)
                .is_err(),
            "not a selected owner: {wrong}"
        );
    }
    assert!(
        indicator
            .project_for_owner(one.root(), &completed, "/threat/indicator/0")
            .is_err(),
        "cannot overwrite sibling-owned attack"
    );
    let unbound = SourceOwnedRecordPlan::compile(&indicator_spec, &reference, &native)?;
    assert!(
        unbound
            .project_for_owner(one.root(), &completed, "/threat/indicator/1")
            .is_err(),
        "owner selector must be compiled"
    );
    for owner in [
        "url",
        "threat.indicator.id",
        "event.ecspect.related_event",
        "threat",
        "threat.indicator.ecspect.indicator.attack_refs",
        "threat..indicator",
    ] {
        assert!(
            SourceOwnedRecordPlan::compile_for_owner(&indicator_spec, &reference, &native, owner)
                .is_err(),
            "unrelated, scalar or undeclared owner: {owner}"
        );
    }
    let mut wrong = indicator_spec.clone();
    wrong["event_binding"] = json!("related_event_attacks");
    assert!(
        SourceOwnedRecordPlan::compile_for_owner(&wrong, &reference, &native, "threat.indicator")
            .is_err()
    );
    for bad_owner in [
        Value::Null,
        json!({"id":["ioc-B"]}),
        json!([null]),
        json!([{"id":["ioc-B"]},42]),
    ] {
        let mut wrong = fixture(context)?;
        wrong["threat"]["indicator"] = bad_owner;
        let bytes = serde_json::to_vec(&wrong)?;
        let document = RawDocument::parse(&bytes)?;
        assert!(
            indicator
                .project_for_owner(one.root(), &document, "/threat/indicator/0")
                .is_err(),
            "original owner shape must be valid"
        );
    }
    Ok(())
}
