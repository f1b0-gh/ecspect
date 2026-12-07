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
fn complete_original_owner_links_authorize_replay_but_each_orphan_refuses() -> Result<(), Error> {
    let native = native()?;
    let mut reference = fixture(include_str!(
        "../../../fixtures/conversion/attack-export/source-reference.json"
    ))?;
    reference["dictionary"] = json!({"types":{"attributes":{"url_t":fixture(include_str!("../../../fixtures/conversion/attack-export/url-type.json"))?}}});
    let declaration = fixture(include_str!(
        "../../../fixtures/conversion/attack-export/declaration.json"
    ))?;
    let plan = SourceOwnedRecordPlan::compile(
        &declaration["source_owned_groups"][0]["records"],
        &reference,
        &native,
    )?;
    let source = RawDocument::parse(br#"[{"tactic":{"uid":"TA0001"}}]"#)?;
    let expected = fixture(include_str!(
        "../../../fixtures/conversion/attack-owners/expected.json"
    ))?;
    let context = RawDocument::parse(include_bytes!(
        "../../../fixtures/conversion/attack-owners/expected.json"
    ))?;
    let result = plan
        .project(source.root(), &context)
        .map_err(|r| Error::Invalid(format!("all original owners: {r:?}")))?;
    assert_eq!(fixture(&result.candidate)?, expected);
    for pointer in [
        "/ecspect/target/event/attack_refs",
        "/ecspect/target/finding/attack_refs",
        "/threat/indicator/0/ecspect/indicator/attack_refs",
        "/threat/indicator/1/ecspect/indicator/attack_refs",
        "/event/ecspect/related_event/0/attack_refs",
        "/event/ecspect/related_event/1/attack_refs",
    ] {
        let mut wrong = expected.clone();
        *wrong
            .pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid("fixture owner missing".into()))? = json!([]);
        let encoded = serde_json::to_vec(&wrong)?;
        let wrong = RawDocument::parse(&encoded)?;
        assert!(
            plan.project(source.root(), &wrong).is_err(),
            "orphan must not be adopted by equality: {pointer}"
        );
    }
    Ok(())
}
