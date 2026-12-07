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
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn installed_attestation_registry_replays_reported_signature_evidence() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.job_query.attestation_list")?;
    let raw = br#"{"class_uid":5010,"activity_id":1,"attestation_list":[{"uid":"reported","signatures":[{"algorithm_id":99,"algorithm":"Vendor form","developer_uid":"source only","digest":{"algorithm_id":3,"value":"reported-digest"}}]}]}"#;
    let mut context = json!({
        "@timestamp":"2026-11-20T12:00:00Z",
        "ecspect":{"target":{"job":{"unmapped_type_code":0},"query":{"result":"exists"}}},
        "entity":{"name":"observed-job"},
        "event":{"action":"query","dataset":"qualification.attestation","kind":"asset"},
        "related":[{"hash":["old-digest"]}]
    });
    let original = serde_json::to_vec(&context)?;
    let proof = FreshRecordPreconditions {
        source_sha256: digest(raw),
        context_sha256: digest(&original),
    };
    let associations = BTreeMap::new();
    let result = plan.project_with_evidence(raw, &original, &associations, Some(&proof))?;
    let candidate = result.candidate.as_deref().ok_or_else(|| {
        Error::Invalid(format!(
            "Installed attestation route refused: {:?}",
            result.report
        ))
    })?;
    context["related"] = json!([{"hash":["old-digest"]}, {"hash":["reported-digest"]}]);
    context["event"]["ecspect"]["attestations"] = json!([{
        "uid":"reported",
        "signatures":[{
            "unmapped_algorithm_code":99, "algorithm_label":"Vendor form",
            "digest":{"algorithm":"sha256","value_ref":"/related/1/hash/0"}
        }]
    }]);
    assert_eq!(serde_json::from_str::<Value>(candidate)?, context);
    assert_eq!(result.original, raw);
    let report = result
        .report
        .fresh_records
        .ok_or_else(|| Error::Invalid("Missing installed attestation report".into()))?;
    assert_eq!(report.references.len(), 1);
    assert_eq!(
        report.unconverted_source_paths,
        ["/attestation_list/0/signatures/0/developer_uid"]
    );

    let stale =
        plan.project_with_evidence(raw, candidate.as_bytes(), &associations, Some(&proof))?;
    assert!(stale.candidate.is_none() && stale.report.fresh_records.is_none());
    assert!(matches!(stale.report.refusal, Some(Refusal::Association)));
    Ok(())
}
