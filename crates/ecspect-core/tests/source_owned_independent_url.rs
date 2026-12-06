#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
#[test]
fn attack_urls_must_not_complete_dangling_email_source_references() -> Result<(), Error> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/attack-class-routes/cases.json"
    ))?;
    let case = cases
        .iter()
        .find(|c| c["id"] == "ocsf.email_url_activity.attacks" && c["activity"] == 1)
        .ok_or_else(|| Error::Invalid("missing independent email URL case".into()))?;
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, "ocsf.email_url_activity.attacks")?;
    let raw = serde_json::to_vec(&case["source"])?;
    let context = serde_json::to_vec(&case["context"])?;
    let positive = plan.project(&raw, &context)?;
    let candidate = positive
        .candidate
        .ok_or_else(|| Error::Invalid(format!("positive context: {:?}", positive.report)))?;
    assert_eq!(serde_json::from_str::<Value>(&candidate)?, case["expected"]);
    let mut missing = case["context"].clone();
    missing
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("object context".into()))?
        .remove("url");
    let mut out_of_bounds = case["context"].clone();
    out_of_bounds["ecspect"]["target"]["email_source"]["url_ref"] = json!("/url/1");
    for (label, bad) in [
        ("absent original URL", missing),
        ("reference beyond original pool", out_of_bounds),
    ] {
        let context = serde_json::to_vec(&bad)?;
        let result = plan.project(&raw, &context)?;
        assert!(
            result.candidate.is_none(),
            "attack values supplied an unrelated email source identity: {label}"
        );
        assert_eq!(result.original, raw);
        assert_eq!(result.context, context);
    }
    Ok(())
}
