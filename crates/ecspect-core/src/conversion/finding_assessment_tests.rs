//! Incident annotations preserve the original finding class, action and outcome.
#![forbid(unsafe_code)]
use super::finding_test_context as fixture;
use crate::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, registry},
};
use serde_json::{Value, json};
use std::path::PathBuf;

fn root() -> PathBuf {
    std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn verify(plan: &ConversionPlan, raw: &Value, ctx: &Value, expected: &Value) -> Result<(), Error> {
    let source = serde_json::to_vec(raw)?;
    let context = serde_json::to_vec(ctx)?;
    let result = plan.project(&source, &context)?;
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid(format!("assessment refused: {:?}", result.report)))?;
    assert_eq!(serde_json::from_str::<Value>(candidate)?, *expected);
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    assert!(!result.report.complete_source_conversion);
    assert_eq!(
        plan.project(&source, candidate.as_bytes())?
            .candidate
            .as_deref(),
        Some(candidate)
    );
    Ok(())
}

fn check(plan: &ConversionPlan, class: &str, uid: u64) -> Result<(), Error> {
    assert_eq!(plan.identity().source.class_uid, uid);
    let activities: &[u64] = if class == "data_security_finding" {
        &[0, 1, 2, 3, 4, 99]
    } else {
        &[0, 1, 2, 3, 99]
    };
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<std::collections::BTreeSet<_>>(),
        activities.iter().copied().collect()
    );
    for &activity in activities {
        let ctx = fixture::context(class, activity);
        let base =
            json!({"class_uid":uid,"activity_id":activity,"metadata":{"profiles":["incident"]}});
        verify(plan, &base, &ctx, &ctx)?;
        for (field, known) in [
            (
                "priority",
                vec![
                    (1, "Low", "low"),
                    (2, "Medium", "medium"),
                    (3, "High", "high"),
                    (4, "Critical", "critical"),
                ],
            ),
            (
                "verdict",
                vec![
                    (1, "False Positive", "false_positive"),
                    (2, "True Positive", "true_positive"),
                    (3, "Disregard", "disregard"),
                    (4, "Suspicious", "suspicious"),
                    (5, "Benign", "benign"),
                    (6, "Test", "test"),
                    (7, "Insufficient Data", "insufficient_data"),
                    (8, "Security Risk", "security_risk"),
                    (9, "Managed Externally", "managed_externally"),
                    (10, "Duplicate", "duplicate"),
                ],
            ),
        ] {
            let mut cases = vec![
                (None, Some("Source annotation"), None, None),
                (Some(0), None, None, Some(0)),
                (Some(0), Some("Unknown"), None, Some(0)),
                (Some(99), Some("Provider assessment"), None, Some(99)),
            ];
            for (code, caption, target) in known {
                cases.push((Some(code), None, Some(target), None));
                cases.push((Some(code), Some(caption), Some(target), None));
            }
            for (code, caption, value, unmapped) in cases {
                let mut raw = base.clone();
                let mut expected = ctx.clone();
                if let Some(code) = code {
                    raw[format!("{field}_id")] = json!(code);
                }
                if let Some(caption) = caption {
                    raw[field] = json!(caption);
                    expected["event"]["ecspect"]["finding_context"][format!("{field}_label")] =
                        json!(caption);
                }
                if let Some(value) = value {
                    expected["event"]["ecspect"]["finding_context"][field] = json!(value);
                }
                if let Some(code) = unmapped {
                    expected["event"]["ecspect"]["finding_context"]
                        [format!("unmapped_{field}_code")] = json!(code);
                }
                verify(plan, &raw, &ctx, &expected)?;
            }
            for value in [
                Value::Null,
                json!(true),
                json!("1"),
                json!(-1),
                json!(1.5),
                json!(98),
                json!(99),
            ] {
                let mut bad = base.clone();
                bad[format!("{field}_id")] = value;
                assert!(
                    plan.project(&serde_json::to_vec(&bad)?, &serde_json::to_vec(&ctx)?)?
                        .candidate
                        .is_none()
                );
            }
            for caption in [Value::Null, json!([]), json!("Wrong known caption")] {
                let mut bad = base.clone();
                bad[format!("{field}_id")] = json!(1);
                bad[field] = caption;
                assert!(
                    plan.project(&serde_json::to_vec(&bad)?, &serde_json::to_vec(&ctx)?)?
                        .candidate
                        .is_none()
                );
            }
            let mut raw = base.clone();
            raw[format!("{field}_id")] = json!(1);
            let mut mixed = ctx.clone();
            mixed["event"]["ecspect"]["finding_context"][format!("unmapped_{field}_code")] =
                json!(0);
            assert!(
                plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&mixed)?)?
                    .candidate
                    .is_none()
            );
        }
        for suspected in [false, true] {
            let mut raw = base.clone();
            raw["priority_id"] = json!(1);
            raw["verdict_id"] = json!(2);
            raw["is_suspected_breach"] = json!(suspected);
            let mut expected = ctx.clone();
            let finding = &mut expected["event"]["ecspect"]["finding_context"];
            finding["priority"] = json!("low");
            finding["verdict"] = json!("true_positive");
            finding["suspected_breach"] = json!(suspected);
            verify(plan, &raw, &ctx, &expected)?;
        }
        for value in [Value::Null, json!(0), json!("false"), json!([])] {
            let mut raw = base.clone();
            raw["is_suspected_breach"] = value;
            assert!(
                plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&ctx)?)?
                    .candidate
                    .is_none()
            );
        }
        let mut raw = base.clone();
        raw["priority_id"] = json!(1);
        let mut conflict = ctx.clone();
        conflict["event"]["ecspect"]["finding_context"]["priority"] = json!("critical");
        assert!(
            plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&conflict)?)?
                .candidate
                .is_none()
        );
        if (1..=4).contains(&activity) {
            let mut foreign = ctx.clone();
            foreign["entity"]["sub_type"] = json!("foreign_finding");
            assert!(
                plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&foreign)?)?
                    .candidate
                    .is_none()
            );
        }
    }
    Ok(())
}
fn run(classes: &[(&str, u64)]) -> Result<(), Error> {
    let ids: Vec<_> = classes
        .iter()
        .map(|(class, _)| format!("ocsf.{class}.incident_assessment"))
        .collect();
    let started = std::time::Instant::now();
    let plans = registry::load_many(
        &Catalogue::load(&root())?,
        &ids.iter().map(String::as_str).collect::<Vec<_>>(),
    )?;
    println!(
        "{} plans prepared in {:.3}s",
        plans.len(),
        started.elapsed().as_secs_f64()
    );
    assert_eq!(plans.len(), classes.len());
    let started = std::time::Instant::now();
    for (plan, (class, uid)) in plans.iter().zip(classes) {
        check(plan, class, *uid)?;
    }
    println!(
        "{} classes exercised in {:.3}s",
        classes.len(),
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

#[test]
fn assessment_primary_finding_routes() -> Result<(), Error> {
    run(&[
        ("vulnerability_finding", 2002),
        ("compliance_finding", 2003),
        ("detection_finding", 2004),
        ("data_security_finding", 2006),
    ])
}

#[test]
fn assessment_application_identity_and_incident_routes() -> Result<(), Error> {
    run(&[
        ("application_security_posture_finding", 2007),
        ("iam_analysis_finding", 2008),
        ("incident_finding", 2005),
    ])
}
