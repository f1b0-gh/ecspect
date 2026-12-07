#![forbid(unsafe_code)]

use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions, Refusal},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
fn installed_metadata_registry_keeps_schema_and_reporting_product_distinct() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.job_query.source_reporting_metadata")?;
    let mut context = json!({
        "@timestamp": "2026-11-20T12:00:00Z",
        "ecspect": {"target": {"job": {"unmapped_type_code": 0}, "query": {"result": "exists"},
            "observer": {"product_uid": "release-A"}}},
        "entity": {"name": "observed-job"},
        "event": {"action": "query", "dataset": "qualification.metadata", "kind": "asset"},
        "observer": {"name": "observer-host"}
    });
    let original = serde_json::to_vec(&context)?;
    let raw = br#"{"class_uid":5010,"activity_id":1,"metadata":{"version":"1.9.0","product":{"uid":"release-A","uid_numeric":9007199254740993,"name":"scheduler","version":"7.3.1","language":"en"}}}"#;
    let proofs = FreshRecordPreconditions {
        source_sha256: digest(raw),
        context_sha256: digest(&original),
    };
    let associations = BTreeMap::new();
    let result = plan.project_with_evidence(raw, &original, &associations, Some(&proofs))?;
    let candidate = result.candidate.as_deref().ok_or_else(|| {
        Error::Invalid(format!(
            "Installed metadata route refused: {:?}",
            result.report
        ))
    })?;
    context["event"]["ecspect"]["source_schema"] = json!({"version":"1.9.0"});
    context["observer"]["product"] = json!("scheduler");
    context["observer"]["version"] = json!("7.3.1");
    context["ecspect"]["target"]["observer"]["product_uid_numeric"] = json!(9007199254740993_i64);
    assert_eq!(serde_json::from_str::<Value>(candidate)?, context);
    assert_eq!(result.original, raw);
    let report = result
        .report
        .fresh_records
        .ok_or_else(|| Error::Invalid("Missing installed metadata report".into()))?;
    assert_eq!(
        report.unconverted_source_paths,
        ["/metadata/product/language"]
    );
    let stale =
        plan.project_with_evidence(raw, candidate.as_bytes(), &associations, Some(&proofs))?;
    assert!(stale.candidate.is_none());
    assert!(matches!(stale.report.refusal, Some(Refusal::Association)));

    let unknown = serde_json::to_vec(&json!({
        "@timestamp": "2026-11-20T12:00:00Z",
        "ecspect": {"normalization": {"unmapped": [{"reason":"unknown_value","source_field":"activity_id"}]}},
        "event": {"dataset":"qualification.metadata","kind":"event"},
    }))?;
    let bad = br#"{"class_uid":5010,"activity_id":0,"metadata":{"version":"1.9.0","product":{"name":"scheduler","uid":""}}}"#;
    let invalid = plan.project_with_evidence(
        bad,
        &unknown,
        &associations,
        Some(&FreshRecordPreconditions {
            source_sha256: digest(bad),
            context_sha256: digest(&unknown),
        }),
    )?;
    assert!(invalid.candidate.is_none());
    assert!(matches!(
        invalid.report.refusal,
        Some(Refusal::TargetInvalid)
    ));
    assert!(invalid.report.fresh_records.is_none());
    Ok(())
}
