#![forbid(unsafe_code)]
use ecspect_core::{catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{error::Error, path::PathBuf};

#[test]
fn preserves_share_expiration_across_both_source_classes() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plans = ConversionPlan::load_many(
        &catalogue,
        &[
            "ocsf.file_hosting.share_expiration",
            "ocsf.network_file_activity.share_expiration",
        ],
    )?;
    let activities = [
        "upload",
        "download",
        "update",
        "delete",
        "rename",
        "copy",
        "move",
        "restore",
        "preview",
        "lock",
        "unlock",
        "share",
        "unshare",
        "open",
        "sync_enable",
        "sync_disable",
        "access_check",
    ];
    let utc = "2026-01-01T00:00:00.123Z";
    let mut checked = 0;
    for (plan, class_uid, maximum) in [(&plans[0], 6006, 17), (&plans[1], 4010, 16)] {
        for id in (1..=maximum).chain([0, 99]) {
            let mut context = json!({
                "@timestamp":"2025-12-31T23:59:00.000Z",
                "event":{"kind":"event","dataset":"qualification.share","sequence":9007199254740993u64}
            });
            if (1..=maximum).contains(&id) {
                context["event"]["category"] = json!(["file"]);
                context["file"] =
                    json!({"name":"observed-content.txt","path":"/observed/content.txt"});
                context["ecspect"] = json!({"class":"content","activity":activities[id-1]});
                if class_uid == 4010 {
                    context["network"] = json!({"protocol":"smb"});
                }
            } else {
                let reason = if id == 0 {
                    "unknown_value"
                } else {
                    "unsupported"
                };
                context["event"]["action"] = json!("provider share action");
                context["ecspect"] = json!({"normalization":{"unmapped":[{"source_field":"activity_id","reason":reason}]}});
            }
            let context_bytes = serde_json::to_vec(&context)?;
            for (fields, value) in [
                (json!({}), None),
                (json!({"expiration_time":1767225600123i64}), Some(utc)),
                (
                    json!({"expiration_time_dt":"2026-01-01T01:00:00.123+01:00"}),
                    Some(utc),
                ),
                (
                    json!({"expiration_time":1767225600123i64,"expiration_time_dt":utc}),
                    Some(utc),
                ),
            ] {
                let mut source = fields;
                source["class_uid"] = json!(class_uid);
                source["activity_id"] = json!(id);
                let raw = serde_json::to_vec(&source)?;
                let projected = plan.project(&raw, &context_bytes)?;
                assert_eq!(projected.original, raw);
                assert_eq!(projected.context, context_bytes);
                let result = projected.candidate.as_deref().ok_or_else(|| {
                    format!(
                        "{class_uid}/{id} refused: {:?}; target: {:?}",
                        projected.report.refusal, projected.report.target_validation
                    )
                })?;
                let mut expected = context.clone();
                if let Some(value) = value {
                    expected["event"]["ecspect"] = json!({"file_share":{"expiration_time":value}});
                }
                assert_eq!(serde_json::from_str::<Value>(result)?, expected);
                assert!(
                    projected
                        .report
                        .target_validation
                        .as_ref()
                        .is_some_and(|r| r.structure_valid())
                );
                assert_eq!(
                    plan.project(&raw, result.as_bytes())?.candidate.as_deref(),
                    Some(result)
                );
                checked += 1;
            }
            for (fields, reason, changed) in [
                (
                    json!({"expiration_time":1767225600124i64,"expiration_time_dt":utc}),
                    "source_time_conflict",
                    false,
                ),
                (json!({"expiration_time":null}), "source_value", false),
                (
                    json!({"expiration_time_dt":"2026-01-01T00:00:00.123001Z"}),
                    "source_time_precision",
                    false,
                ),
                (json!({"expiration_time_dt":utc}), "target_conflict", true),
            ] {
                let mut source = fields;
                source["class_uid"] = json!(class_uid);
                source["activity_id"] = json!(id);
                let raw = serde_json::to_vec(&source)?;
                let mut supplied = context.clone();
                if changed {
                    supplied["event"]["ecspect"] =
                        json!({"file_share":{"expiration_time":"2026-01-01T00:00:01.000Z"}});
                }
                let supplied = serde_json::to_vec(&supplied)?;
                let rejected = plan.project(&raw, &supplied)?;
                assert!(rejected.candidate.is_none());
                assert_eq!(
                    serde_json::to_value(rejected.report.refusal)?,
                    reason,
                    "{class_uid}/{id}"
                );
                assert_eq!(rejected.original, raw);
                assert_eq!(rejected.context, supplied);
            }
            if class_uid == 4010 && (1..=maximum).contains(&id) {
                let raw = serde_json::to_vec(
                    &json!({"class_uid":class_uid,"activity_id":id,"expiration_time_dt":utc}),
                )?;
                context
                    .as_object_mut()
                    .ok_or("context object required")?
                    .remove("network");
                let unguarded = serde_json::to_vec(&context)?;
                let rejected = plan.project(&raw, &unguarded)?;
                assert!(rejected.candidate.is_none());
                assert_eq!(
                    serde_json::to_value(rejected.report.refusal)?,
                    "context_requirement"
                );
            }
        }
    }
    assert_eq!(checked, 148);
    Ok(())
}
