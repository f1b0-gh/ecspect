//! A profile narrows an existing owner's cardinality without changing its location.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::Value;
use std::path::PathBuf;

#[test]
fn remediation_array_profile_narrows_entity_owner_and_refuses_scalar() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/response/remediation".into(),
            activity: "isolate".into(),
            profiles: vec![
                "profiles/response/event_aggregation".into(),
                "profiles/response/original_size_resource".into(),
            ],
        },
    )?;
    let fixtures: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/class-contexts.json"
    ))?;
    let group = fixtures["groups"]
        .as_array()
        .and_then(|groups| {
            groups
                .iter()
                .find(|g| g["id"] == "ocsf.remediation_activity.whois")
        })
        .ok_or_else(|| Error::Invalid("remediation fixture missing".into()))?;
    let case = group["cases"]
        .as_array()
        .and_then(|cases| cases.iter().find(|c| c["activity"] == 1))
        .ok_or_else(|| Error::Invalid("isolate fixture missing".into()))?;
    let bytes = serde_json::to_vec(&case["context"])?;
    let raw = RawDocument::parse(&bytes)?;
    assert!(plan.validate(&raw).structure_valid());
    let selector = plan.object_selector("entity.target")?;
    let selected = selector.select(&raw)?;
    assert_eq!(selected.occurrences.len(), 1);
    assert_eq!(selected.occurrences[0].pointer, "/entity/target/0");
    let mut scalar = case["context"].clone();
    scalar["entity"]["target"] = scalar["entity"]["target"][0].clone();
    let bytes = serde_json::to_vec(&scalar)?;
    let raw = RawDocument::parse(&bytes)?;
    assert!(!plan.validate(&raw).structure_valid());
    assert!(selector.select(&raw).is_err());
    Ok(())
}
