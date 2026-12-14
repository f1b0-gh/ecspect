//! WHOIS under a finding retains the reported source attribute of its OSINT root.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};

#[test]
fn registered_finding_whois_preserves_reported_source_attribute_and_refuses_wrong_type()
-> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.application_security_posture_finding.whois",
    )?;
    let fixtures: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/class-contexts.json"
    ))?;
    let group = fixtures["groups"]
        .as_array()
        .ok_or_else(|| Error::Invalid("class fixture missing".into()))?
        .iter()
        .find(|g| g["id"] == "ocsf.application_security_posture_finding.whois")
        .ok_or_else(|| Error::Invalid("finding context missing".into()))?;
    let case = &group["cases"][0];
    let source = json!({"class_uid":group["source"]["class_uid"],"activity_id":case["activity"],"osint":[{"name":"dns.question.name","type_id":2,"value":"example.test","whois":{"domain":"example.test"}}]});
    let context = serde_json::to_vec(&case["context"])?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let raw = serde_json::to_vec(&source)?;
    let guards = FreshRecordPreconditions {
        source_sha256: hash(&raw),
        context_sha256: hash(&context),
    };
    let result = plan.project_with_evidence(&raw, &context, &BTreeMap::new(), Some(&guards))?;
    let candidate: Value =
        serde_json::from_str(result.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!("finding WHOIS refused: {:?}", result.report))
        })?)?;
    let index = case["context"]["threat"]["indicator"]
        .as_array()
        .map_or(0, Vec::len);
    assert_eq!(
        candidate["threat"]["indicator"][index]["ecspect"]["indicator"]["source_attribute"],
        "dns.question.name"
    );
    assert_eq!(
        candidate["threat"]["indicator"][index]["name"],
        "example.test"
    );
    assert_eq!(candidate["event"], case["context"]["event"]);
    assert_eq!(
        candidate["ecspect"]["class"],
        case["context"]["ecspect"]["class"]
    );
    let mut malformed = source;
    malformed["osint"][0]["name"] = json!(["dns.question.name"]);
    let bad = serde_json::to_vec(&malformed)?;
    let guards = FreshRecordPreconditions {
        source_sha256: hash(&bad),
        context_sha256: hash(&context),
    };
    assert!(
        plan.project_with_evidence(&bad, &context, &BTreeMap::new(), Some(&guards))?
            .candidate
            .is_none()
    );
    Ok(())
}
