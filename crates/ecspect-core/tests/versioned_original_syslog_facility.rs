//! The original syslog message and its forwarding loggers have separate facility owners.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions, OcsfRelease},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path};
fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
#[test]
fn original_facility_qualifies_codes_and_never_promotes_a_hop() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cat = Catalogue::load(&root)?;
    let base = json!({"@timestamp":"2026-11-20T12:00:00Z","ecspect":{"target":{"job":{"unmapped_type_code":0},"query":{"result":"exists"},"observer":{"product_uid":"release-A"}}},"entity":{"name":"observed-job"},"event":{"action":"query","dataset":"qualification.metadata","kind":"asset"},"observer":{"name":"observer-host"}});
    for (release, version, enabled) in [
        (OcsfRelease::V1_10_0, "1.10.0", true),
        (OcsfRelease::V1_9_0, "1.9.0", false),
    ] {
        let plan = ConversionPlan::load_for_release(
            &cat,
            "ocsf.job_query.source_reporting_metadata",
            release,
        )?;
        for (parts, prior, out) in [
            (
                json!({"log_facility_id":0,"log_facility":"kern"}),
                Value::Null,
                Some(json!({"code":0,"name":"kern"})),
            ),
            (
                json!({"log_facility_id":23}),
                Value::Null,
                Some(json!({"code":23})),
            ),
            (
                json!({"log_facility_id":99,"log_facility":"vendor facility"}),
                Value::Null,
                Some(Value::Null),
            ),
            (
                json!({"log_facility":"kern"}),
                Value::Null,
                Some(Value::Null),
            ),
            (json!({}), Value::Null, Some(Value::Null)),
            (json!({"log_facility_id":24}), Value::Null, None),
            (
                json!({"log_facility_id":0,"log_facility":"local7"}),
                Value::Null,
                None,
            ),
            (json!({"log_facility_id":"0"}), Value::Null, None),
            (json!({"log_facility_id":0}), json!({"priority":187}), None),
            (
                json!({"log_facility_id":0}),
                json!({"facility":{"code":1}}),
                None,
            ),
        ] {
            let mut metadata = parts.clone();
            metadata["version"] = json!(version);
            metadata["product"] = json!({"uid":"release-A","name":"scheduler"});
            metadata["loggers"] = json!([{"name":"forwarder","product":{"name":"relay"},"log_facility_id":3,"log_facility":"daemon"}]);
            let source =
                serde_json::to_vec(&json!({"class_uid":5010,"activity_id":1,"metadata":metadata}))?;
            let mut target = base.clone();
            if !prior.is_null() {
                target["log"] = json!({"syslog":prior});
            }
            let target = serde_json::to_vec(&target)?;
            let p = FreshRecordPreconditions {
                source_sha256: digest(&source),
                context_sha256: digest(&target),
            };
            let result =
                plan.project_with_evidence(&source, &target, &BTreeMap::new(), Some(&p))?;
            assert_eq!(result.original, source);
            if enabled && out.is_none() {
                assert!(result.candidate.is_none() && result.report.refusal.is_some());
                continue;
            }
            let doc: Value =
                serde_json::from_str(result.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!(
                        "Facility {:?} refused: {:?}",
                        parts, result.report.refusal
                    ))
                })?)?;
            if enabled {
                assert_eq!(
                    doc.pointer("/log/syslog/facility")
                        .cloned()
                        .unwrap_or(Value::Null),
                    out.unwrap_or(Value::Null)
                );
            } else {
                assert_eq!(doc.pointer("/log/syslog/facility"), prior.get("facility"));
            }
            assert!(
                result
                    .report
                    .fresh_records
                    .as_ref()
                    .ok_or_else(|| Error::Invalid("Missing fresh-record result".into()))?
                    .unconverted_source_paths
                    .iter()
                    .any(|path| path == "/metadata/loggers")
            );
            if parts.get("log_facility_id") == Some(&json!(99)) {
                assert!(
                    result
                        .report
                        .fresh_records
                        .as_ref()
                        .ok_or_else(|| Error::Invalid("Missing fresh-record result".into()))?
                        .unconverted_source_paths
                        .iter()
                        .any(|path| path == "/metadata/log_facility_id")
                );
            }
        }
    }
    Ok(())
}
