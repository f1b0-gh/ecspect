#![forbid(unsafe_code)]
use ecspect_core::{catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{error::Error, path::PathBuf};

#[test]
fn proactive_scan_command_and_reported_total_keep_their_owners() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.scan_activity.reported_summary")?;
    let activities = [
        "start",
        "complete",
        "cancel",
        "duration_violation",
        "pause_violation",
        "fail",
        "pause",
        "resume",
        "restart",
        "delay",
    ];
    let mut accepted = 0;
    for id in (1..=activities.len()).chain([0, 99]) {
        let mut context = json!({
            "@timestamp":"2026-01-01T00:00:00.000Z",
            "event":{"kind":"event","dataset":"qualification.proactive_scan","sequence":9007199254740993u64}
        });
        if (1..=activities.len()).contains(&id) {
            context["ecspect"] = json!({"class":"scan","activity":activities[id-1]});
            context["entity"] = json!({"id":"independent-scan-result"});
            context["event"]["category"] = json!(["vulnerability"]);
        } else {
            let reason = if id == 0 {
                "unknown_value"
            } else {
                "unsupported"
            };
            context["event"]["action"] = json!("provider scan action");
            context["ecspect"] = json!({"normalization":{"unmapped":[{"source_field":"activity_id","reason":reason}]}});
        }
        let raw_context = serde_json::to_vec(&context)?;
        for (mut source, facts) in [
            (json!({}), Value::Null),
            (
                json!({"command_uid":" 0007-é/あ "}),
                json!({"command_uid":" 0007-é/あ "}),
            ),
            (json!({"total":0}), json!({"items_scanned":0})),
            (
                json!({"command_uid":"","total":9007199254740993u64}),
                json!({"command_uid":"","items_scanned":9007199254740993u64}),
            ),
        ] {
            source["class_uid"] = json!(6007);
            source["activity_id"] = json!(id);
            let raw = serde_json::to_vec(&source)?;
            let result = plan.project(&raw, &raw_context)?;
            let candidate = result.candidate.as_deref().ok_or_else(|| {
                format!(
                    "activity {id}: {:?}, target {:?}",
                    result.report.refusal, result.report.target_validation
                )
            })?;
            let mut expected = context.clone();
            if !facts.is_null() {
                expected["event"]["ecspect"] = json!({"scan_summary":facts});
            }
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, raw);
            assert_eq!(result.context, raw_context);
            assert!(
                result
                    .report
                    .target_validation
                    .as_ref()
                    .is_some_and(|r| r.structure_valid())
            );
            assert_eq!(
                plan.project(&raw, candidate.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(candidate)
            );
            accepted += 1;
        }
        for (mut source, conflict) in [
            (json!({"command_uid":null}), false),
            (json!({"command_uid":45}), false),
            (json!({"total":-1,"command_uid":"valid"}), false),
            (json!({"total":1.5}), false),
            (json!({"total":9223372036854775808u64}), false),
            (json!({"total":1,"command_uid":"valid"}), true),
        ] {
            source["class_uid"] = json!(6007);
            source["activity_id"] = json!(id);
            let raw = serde_json::to_vec(&source)?;
            let mut supplied = context.clone();
            if conflict {
                supplied["event"]["ecspect"] = json!({"scan_summary":{"items_scanned":2}});
            }
            let supplied = serde_json::to_vec(&supplied)?;
            let result = plan.project(&raw, &supplied)?;
            assert!(result.candidate.is_none());
            assert_eq!(result.original, raw);
            assert_eq!(result.context, supplied);
            assert_eq!(
                serde_json::to_value(result.report.refusal)?,
                if conflict {
                    "target_conflict"
                } else {
                    "source_value"
                },
                "activity {id}"
            );
        }
    }
    assert_eq!(accepted, 48);
    Ok(())
}
