//! Security-control risk does not change aircraft facts or reported flight activity.
#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

fn verify(
    plan: &ConversionPlan,
    raw: &Value,
    context: &Value,
    expected: Option<&Value>,
) -> Result<(), Error> {
    let source = serde_json::to_vec(raw)?;
    let ctx = serde_json::to_vec(context)?;
    let result = plan.project(&source, &ctx)?;
    assert_eq!(result.original, source);
    assert_eq!(result.context, ctx);
    assert!(!result.report.complete_source_conversion);
    if let Some(expected) = expected {
        let candidate = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("aviation risk refused: {:?}", result.report)))?;
        assert_eq!(serde_json::from_str::<Value>(candidate)?, *expected);
        assert_eq!(
            plan.project(&source, candidate.as_bytes())?
                .candidate
                .as_deref(),
            Some(candidate)
        );
    } else {
        assert!(result.candidate.is_none(), "invalid source accepted: {raw}");
    }
    Ok(())
}

fn exercise(class: &str, uid: u64, native: &str) -> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let aircraft: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/original-size-special/aircraft-context.json"),
    )?)?;
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        &format!("ocsf.{class}.risk_alert"),
    )?;
    assert_eq!(plan.identity().source.class_uid, uid);
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<Vec<_>>(),
        [1, 2, 0, 99]
    );
    for activity in [0, 1, 2, 99] {
        let context = if matches!(activity, 0 | 99) {
            json!({"@timestamp":"2026-11-25T12:00:00Z", "event":{"dataset":"qualification.aviation_risk", "action":"provider.aviation_observation", "sequence":9007199254740993_i64},
                "ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id", "reason":if activity==0 {"unknown_value"} else {"unsupported"}}]}}})
        } else {
            let mut value = aircraft.clone();
            value["ecspect"]["class"] = json!(native);
            value["ecspect"]["activity"] = json!(if activity == 1 { "capture" } else { "record" });
            value
        };
        let base = json!({"class_uid":uid, "activity_id":activity, "metadata":{"profiles":["security_control"]}});
        verify(&plan, &base, &context, Some(&context))?;
        for (code, caption, target) in [
            (0, "Info", "info"),
            (1, "Low", "low"),
            (2, "Medium", "medium"),
            (3, "High", "high"),
            (4, "Critical", "critical"),
        ] {
            for label in [None, Some(caption)] {
                for alert in [None, Some(false), Some(true)] {
                    let mut source = base.clone();
                    source["risk_level_id"] = json!(code);
                    let mut expected = context.clone();
                    expected["event"]["ecspect"]["security_control"] = json!({"risk_level":target});
                    if let Some(label) = label {
                        source["risk_level"] = json!(label);
                        expected["event"]["ecspect"]["security_control"]["risk_level_label"] =
                            json!(label);
                    }
                    if let Some(alert) = alert {
                        source["is_alert"] = json!(alert);
                        expected["event"]["ecspect"]["security_control"]["is_alert"] = json!(alert);
                    }
                    verify(&plan, &source, &context, Some(&expected))?;
                }
            }
        }
        for code in [None, Some(99)] {
            let mut source = base.clone();
            source["risk_level"] = json!("Provider risk");
            let mut expected = context.clone();
            expected["event"]["ecspect"]["security_control"] =
                json!({"risk_level_label":"Provider risk"});
            if let Some(code) = code {
                source["risk_level_id"] = json!(code);
                expected["event"]["ecspect"]["security_control"]["risk_unmapped_code"] =
                    json!(code);
            }
            verify(&plan, &source, &context, Some(&expected))?;
        }
        for alert in [false, true] {
            let mut source = base.clone();
            source["is_alert"] = json!(alert);
            let mut expected = context.clone();
            expected["event"]["ecspect"]["security_control"] = json!({"is_alert":alert});
            verify(&plan, &source, &context, Some(&expected))?;
        }
        for patch in [
            json!({"risk_level_id":null}),
            json!({"risk_level_id":false}),
            json!({"risk_level_id":"0"}),
            json!({"risk_level_id":-1}),
            json!({"risk_level_id":5}),
            json!({"risk_level_id":0.5}),
            json!({"risk_level_id":99}),
            json!({"risk_level_id":99,"risk_level":" "}),
            json!({"risk_level_id":0,"risk_level":"Unknown"}),
            json!({"risk_level":null}),
            json!({"risk_level":[]}),
            json!({"is_alert":null}),
            json!({"is_alert":0}),
            json!({"is_alert":"false"}),
        ] {
            let mut source = base.clone();
            let fields = patch
                .as_object()
                .ok_or_else(|| Error::Invalid("object fixture required".into()))?;
            for (field, value) in fields {
                source[field] = value.clone();
            }
            verify(&plan, &source, &context, None)?;
        }
        let mut source = base.clone();
        source["risk_level_id"] = json!(0);
        source["is_alert"] = json!(true);
        for existing in [
            json!({"risk_level":"critical"}),
            json!({"is_alert":false}),
            json!({"risk_unmapped_code":99,"risk_level_label":"Provider risk"}),
        ] {
            let mut conflict = context.clone();
            conflict["event"]["ecspect"]["security_control"] = existing;
            verify(&plan, &source, &conflict, None)?;
        }
        let mut foreign = source.clone();
        foreign["class_uid"] = json!(2001);
        verify(&plan, &foreign, &context, None)?;
        if matches!(activity, 1 | 2) {
            let mut foreign = context.clone();
            foreign["ecspect"]["class"] = json!("finding");
            verify(&plan, &source, &foreign, None)?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "outside delivery scope: aviation and Unmanned Systems; retained historical source only"]
fn drone_security_risk_preserves_flight_and_aircraft_context() -> Result<(), Error> {
    exercise("drone_flights_activity", 8001, "drone_flight")
}

#[test]
#[ignore = "outside delivery scope: aviation and Unmanned Systems; retained historical source only"]
fn airborne_security_risk_preserves_capture_and_record_context() -> Result<(), Error> {
    exercise("airborne_broadcast_activity", 8002, "airborne_broadcast")
}
