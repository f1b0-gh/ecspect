#![forbid(unsafe_code)]
use ecspect_core::{catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{error::Error, path::PathBuf};

#[test]
fn dns_query_and_response_timestamps_keep_their_own_meanings() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plans = ConversionPlan::load_many(&catalogue, &["ocsf.dns_activity.message_times"])?;
    let [plan] = plans.as_slice() else {
        return Err("expected exactly one DNS message-time plan".into());
    };
    let query = "2026-01-01T00:00:00.123Z";
    let response = "2026-01-01T00:00:00.127Z";
    for (activity_id, activity) in [
        (0, None),
        (1, Some("query")),
        (2, Some("response")),
        (6, Some("traffic")),
        (99, None),
    ] {
        let mut original = json!({
            "@timestamp": "2026-01-01T00:00:01.000Z",
            "event": {"kind":"event","dataset":"qualification.dns","action":"provider action","sequence":9007199254740993u64},
        });
        if let Some(activity) = activity {
            original["ecspect"] = json!({"class":"dns","activity":activity});
            original["network"] = json!({"protocol":"dns"});
            original["event"]["category"] = json!(["network"]);
        } else {
            original["ecspect"] = json!({"normalization":{"unmapped":[{"source_field":"activity_id","reason":if activity_id == 0 { "unknown_value" } else { "unsupported" }}]}});
        }
        let context = serde_json::to_vec(&original)?;
        for (fields, expected) in [
            (json!({}), Value::Null),
            (
                json!({"query_time":1767225600123i64}),
                json!({"query_time":query}),
            ),
            (
                json!({"response_time_dt":"2026-01-01T01:00:00.127+01:00"}),
                json!({"response_time":response}),
            ),
            (
                json!({"query_time_dt":query,"query_time":1767225600123i64,"response_time":1767225600127i64,"response_time_dt":response}),
                json!({"query_time":query,"response_time":response}),
            ),
        ] {
            let mut event = fields;
            event["class_uid"] = json!(4003);
            event["activity_id"] = json!(activity_id);
            let source = serde_json::to_vec(&event)?;
            let result = plan.project(&source, &context)?;
            assert_eq!(result.original, source);
            assert_eq!(result.context, context);
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| format!("activity {activity_id}: {:?}", result.report.refusal))?;
            let mut output = original.clone();
            if !expected.is_null() {
                output["event"]["ecspect"] = json!({"dns_timing":expected});
            }
            assert_eq!(serde_json::from_str::<Value>(candidate)?, output);
            assert!(
                result
                    .report
                    .target_validation
                    .as_ref()
                    .is_some_and(|r| r.structure_valid())
            );
            let retry = plan.project(&source, candidate.as_bytes())?;
            assert_eq!(retry.candidate.as_deref(), Some(candidate));
        }
        for (fields, refusal) in [
            (
                json!({"query_time":1767225600123i64,"query_time_dt":response}),
                "source_time_conflict",
            ),
            (json!({"response_time":null}), "source_value"),
            (
                json!({"query_time_dt":"2026-01-01T00:00:00.123001Z"}),
                "source_time_precision",
            ),
        ] {
            let mut event = fields;
            event["class_uid"] = json!(4003);
            event["activity_id"] = json!(activity_id);
            let source = serde_json::to_vec(&event)?;
            let result = plan.project(&source, &context)?;
            assert!(result.candidate.is_none());
            assert_eq!(serde_json::to_value(result.report.refusal)?, refusal);
            assert_eq!(result.original, source);
            assert_eq!(result.context, context);
        }
    }
    Ok(())
}
