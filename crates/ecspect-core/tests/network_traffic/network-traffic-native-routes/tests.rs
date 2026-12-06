//! Registered class conversion, independent result oracle and original peer guards.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::OnceLock};

fn plan() -> Result<&'static ConversionPlan, Error> {
    static PLAN: OnceLock<Result<ConversionPlan, String>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        Catalogue::load(&root)
            .and_then(|catalogue| ConversionPlan::load(&catalogue, "ocsf.network_activity.traffic"))
            .map_err(|e| e.to_string())
    })
    .as_ref()
    .map_err(|e| Error::Invalid(e.clone()))
}
fn cases() -> Result<Vec<Value>, Error> {
    serde_json::from_str(include_str!("fixture/cases.json")).map_err(Error::from)
}
#[test]
fn registered_traffic_preserves_all_fields_on_nine_routes_and_replays() -> Result<(), Error> {
    let plan = plan()?;
    assert_eq!(
        plan.source_descriptions()
            .keys()
            .filter(|key| *key == "traffic" || key.starts_with("traffic."))
            .count(),
        30
    );
    for case in cases()? {
        let raw = serde_json::to_vec(&case["source"])?;
        let context = serde_json::to_vec(&case["context"])?;
        let result = plan.project(&raw, &context)?;
        let candidate = result.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!(
                "activity {}: {:?}",
                case["activity"], result.report
            ))
        })?;
        assert_eq!(
            serde_json::from_str::<Value>(candidate)?,
            case["expected"],
            "activity {}",
            case["activity"]
        );
        assert_eq!(result.original, raw);
        assert_eq!(result.context, context);
        assert_eq!(
            serde_json::to_value(&result.report)?["identity_verifications"]
                .as_array()
                .map(Vec::len),
            Some(2)
        );
        assert_eq!(
            plan.project(&raw, candidate.as_bytes())?
                .candidate
                .as_deref(),
            Some(candidate)
        );
    }
    Ok(())
}
#[test]
fn traffic_refuses_wrong_peer_bad_shape_and_counter_conflict_atomically() -> Result<(), Error> {
    let plan = plan()?;
    for case in cases()? {
        for change in 0..5 {
            let mut source = case["source"].clone();
            let mut context = case["context"].clone();
            match change {
                0 => source["src_endpoint"]["ip"] = json!("203.0.113.99"),
                1 => context["destination"] = json!([{"ip":"198.51.100.20"}]),
                2 => source["traffic"] = json!(null),
                3 => source["traffic"] = json!([source["traffic"].clone()]),
                _ => context["source"]["bytes"] = json!(7),
            }
            let raw = serde_json::to_vec(&source)?;
            let bytes = serde_json::to_vec(&context)?;
            let result = plan.project(&raw, &bytes)?;
            assert!(
                result.candidate.is_none(),
                "activity {} change {change}",
                case["activity"]
            );
            assert_eq!(result.original, raw);
            assert_eq!(result.context, bytes);
        }
    }
    Ok(())
}
#[test]
fn missing_traffic_does_not_invent_counters_windows_or_peer_evidence() -> Result<(), Error> {
    let plan = plan()?;
    for case in cases()? {
        let source = json!({"class_uid":4001,"activity_id":case["activity"]});
        let raw = serde_json::to_vec(&source)?;
        let context = serde_json::to_vec(&case["context"])?;
        let result = plan.project(&raw, &context)?;
        let candidate = result
            .candidate
            .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
        assert_eq!(serde_json::from_str::<Value>(&candidate)?, case["context"]);
        assert!(
            serde_json::to_value(&result.report)?
                .get("identity_verifications")
                .is_none()
        );
    }
    Ok(())
}

#[test]
fn registered_timespan_recommendations_keep_facts_and_report_source_occurrences()
-> Result<(), Error> {
    let plan = plan()?;
    for case in cases()? {
        for (span, normalized, id, related, reference) in [
            (
                json!({"duration_secs":1,"duration_days":0,"type_id":2,"type":"Seconds"}),
                json!({"duration_seconds":1,"duration_days":0,"span_type":"seconds","span_type_label":"Seconds"}),
                "compound_duration_recommends_other",
                json!(["duration_secs", "duration_days", "type_id"]),
                "/objects/timespan/description",
            ),
            (
                json!({"start_time":1000,"type_id":9,"type":"Time Interval"}),
                json!({"start_millis":1000,"span_type":"interval","span_type_label":"Time Interval"}),
                "interval_recommends_epoch_bounds",
                json!(["end_time"]),
                "/objects/timespan/attributes/type_id/enum/9/description",
            ),
        ] {
            let mut source = case["source"].clone();
            source["traffic"]["timespan"] = span;
            let mut expected = case["expected"].clone();
            expected["event"]["ecspect"]["traffic_observation"][0]["timespan"] = normalized;
            let raw = serde_json::to_vec(&source)?;
            let context = serde_json::to_vec(&case["context"])?;
            let result = plan.project(&raw, &context)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            let report = serde_json::to_value(&result.report)?;
            let warnings = &report["source_owned_groups"][0]["advisories"];
            assert_eq!(warnings.as_array().map(Vec::len), Some(1));
            assert_eq!(warnings[0]["id"], id);
            assert_eq!(warnings[0]["related_fields"], related);
            assert_eq!(warnings[0]["source_pointer"], "/traffic/timespan");
            assert_eq!(warnings[0]["source_reference"], reference);
            assert_eq!(warnings[0]["severity"], "warning");
            assert_eq!(result.original, raw);
            assert_eq!(result.context, context);
            let replay = plan.project(&raw, candidate.as_bytes())?;
            assert_eq!(replay.candidate.as_deref(), Some(candidate));
            assert_eq!(
                serde_json::to_value(&replay.report)?["source_owned_groups"][0]["advisories"],
                *warnings
            );
        }
    }
    Ok(())
}
