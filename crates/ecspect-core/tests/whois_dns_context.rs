//! WHOIS class fixtures must already satisfy their independently selected native class.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::path::PathBuf;

#[test]
fn dns_traffic_context_matches_native_dns_class_and_refuses_network_class() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/network/dns".into(),
            activity: "traffic".into(),
            profiles: vec!["profiles/network/event_aggregation".into()],
        },
    )?;
    let fixture: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/class-contexts.json"
    ))?;
    let groups = fixture["groups"]
        .as_array()
        .ok_or_else(|| Error::Invalid("groups missing".into()))?;
    let group = groups
        .iter()
        .find(|g| g["id"] == "ocsf.dns_activity.whois")
        .ok_or_else(|| Error::Invalid("DNS fixture missing".into()))?;
    let cases = group["cases"]
        .as_array()
        .ok_or_else(|| Error::Invalid("cases missing".into()))?;
    let case = cases
        .iter()
        .find(|c| c["activity"] == 6)
        .ok_or_else(|| Error::Invalid("traffic fixture missing".into()))?;
    let context = &case["context"];
    let bytes = serde_json::to_vec(context)?;
    let original = RawDocument::parse(&bytes)?;
    let report = plan.validate(&original);
    assert!(
        report.structure_valid(),
        "DNS traffic fixture must be a valid native context: {report:?}"
    );
    let mut wrong = context.clone();
    wrong["ecspect"]["class"] = json!("network");
    let bytes = serde_json::to_vec(&wrong)?;
    let raw = RawDocument::parse(&bytes)?;
    assert!(
        !plan.validate(&raw).structure_valid(),
        "a mismatched native class must remain invalid"
    );
    Ok(())
}
