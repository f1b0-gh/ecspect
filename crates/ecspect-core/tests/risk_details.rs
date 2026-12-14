//! Source explanations remain free text; risk level, alertability and context are independent.
#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{fs, path::PathBuf, time::Instant};
#[path = "support/finding_context.rs"]
mod finding;

fn verify(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    expected: Option<&Value>,
) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    let ctx = serde_json::to_vec(context)?;
    let result = plan.project(&raw, &ctx)?;
    assert_eq!(result.original, raw);
    assert_eq!(result.context, ctx);
    assert!(!result.report.complete_source_conversion);
    if let Some(expected) = expected {
        let candidate = result.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!("risk explanation refused: {:?}", result.report))
        })?;
        assert_eq!(serde_json::from_str::<Value>(candidate)?, *expected);
        assert_eq!(
            plan.project(&raw, candidate.as_bytes())?
                .candidate
                .as_deref(),
            Some(candidate)
        );
    } else {
        assert!(
            result.candidate.is_none(),
            "invalid risk explanation accepted"
        );
    }
    Ok(())
}

fn exercise(class: &str, uid: u64, aviation: Option<&str>) -> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let aircraft: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/original-size-special/aircraft-context.json"),
    )?)?;
    let start = Instant::now();
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        &format!("ocsf.{class}.risk_details"),
    )?;
    let preparation_seconds = start.elapsed().as_secs_f64();
    assert_eq!(plan.identity().source.class_uid, uid);
    assert_eq!(
        plan.rules()
            .iter()
            .flat_map(|r| r.targets())
            .collect::<Vec<_>>(),
        [("event.ecspect.security_control.risk_details", "wildcard")]
    );
    let activities: &[u64] = if aviation.is_some() {
        &[0, 1, 2, 99]
    } else if uid == 2006 {
        &[0, 1, 2, 3, 4, 99]
    } else {
        &[0, 1, 2, 3, 99]
    };
    let assertions = Instant::now();
    let mut accepted = 0;
    let mut refused = 0;
    let long = "Évaluation 🦀\n".repeat(4_000);
    for &activity in activities {
        let mut context = if let Some(native) = aviation {
            if matches!(activity, 0 | 99) {
                json!({"@timestamp":"2026-11-25T12:00:00Z","event":{"dataset":"qualification.risk_details","action":"provider.observation"},
                    "ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id","reason":if activity==0 {"unknown_value"} else {"unsupported"}}]}}})
            } else {
                let mut value = aircraft.clone();
                value["ecspect"]["class"] = json!(native);
                value["ecspect"]["activity"] =
                    json!(if activity == 1 { "capture" } else { "record" });
                value
            }
        } else {
            finding::context(class, activity)
        };
        context["event"]["ecspect"]["security_control"] =
            json!({"risk_level":"info","is_alert":false});
        let base = json!({"class_uid":uid,"activity_id":activity});
        verify(&plan, &base, &context, Some(&context))?;
        accepted += 1;
        for text in ["", " \t ", "Source: ÉLEVÉ\nraw \\ text 🦀", long.as_str()] {
            let mut source = base.clone();
            source["risk_details"] = json!(text);
            let mut expected = context.clone();
            expected["event"]["ecspect"]["security_control"]["risk_details"] = json!(text);
            verify(&plan, &source, &context, Some(&expected))?;
            accepted += 1;
            let mut conflict = context.clone();
            conflict["event"]["ecspect"]["security_control"]["risk_details"] = json!("different");
            verify(&plan, &source, &conflict, None)?;
            refused += 1;
        }
        for value in [json!(null), json!(true), json!(0), json!([]), json!({})] {
            let mut source = base.clone();
            source["risk_details"] = value;
            verify(&plan, &source, &context, None)?;
            refused += 1;
        }
        let mut without_source = context.clone();
        without_source["event"]["ecspect"]["security_control"]["risk_details"] =
            json!("not reported");
        verify(&plan, &base, &without_source, None)?;
        refused += 1;
        let mut foreign = base.clone();
        foreign["class_uid"] = json!(1001);
        verify(&plan, &foreign, &context, None)?;
        refused += 1;
    }
    assert_eq!(accepted, activities.len() * 5);
    assert_eq!(refused, activities.len() * 11);
    eprintln!(
        "risk_details {class}: preparation_seconds={preparation_seconds:.3} assertions_seconds={:.3} accepted={accepted} replayed={accepted} refused={refused}",
        assertions.elapsed().as_secs_f64()
    );
    Ok(())
}

#[test]
fn legacy_risk_details_keep_source_explanation() -> Result<(), Error> {
    exercise("security_finding", 2001, None)
}
#[test]
fn detection_risk_details_keep_source_explanation() -> Result<(), Error> {
    exercise("detection_finding", 2004, None)
}
#[test]
fn data_security_risk_details_keep_source_explanation() -> Result<(), Error> {
    exercise("data_security_finding", 2006, None)
}
#[test]
#[ignore = "outside delivery scope: aviation and Unmanned Systems; retained historical source only"]
fn airborne_risk_details_keep_source_explanation() -> Result<(), Error> {
    exercise(
        "airborne_broadcast_activity",
        8002,
        Some("airborne_broadcast"),
    )
}
#[test]
#[ignore = "outside delivery scope: aviation and Unmanned Systems; retained historical source only"]
fn drone_risk_details_keep_source_explanation() -> Result<(), Error> {
    exercise("drone_flights_activity", 8001, Some("drone_flight"))
}
