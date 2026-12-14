//! Reported risk, alertability and lifecycle state stay independent facts.
#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::path::PathBuf;
#[path = "support/finding_context.rs"]
mod fixture;

fn root() -> PathBuf {
    std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn accept(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    expected: &Value,
) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    let ctx = serde_json::to_vec(context)?;
    let result = plan.project(&raw, &ctx)?;
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid(format!("reported fact refused: {:?}", result.report)))?;
    assert_eq!(serde_json::from_str::<Value>(candidate)?, *expected);
    assert_eq!(result.original, raw);
    assert_eq!(result.context, ctx);
    assert!(!result.report.complete_source_conversion);
    assert_eq!(
        plan.project(&raw, candidate.as_bytes())?
            .candidate
            .as_deref(),
        Some(candidate)
    );
    Ok(())
}

fn refuse(plan: &ConversionPlan, source: &Value, context: &Value) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    let ctx = serde_json::to_vec(context)?;
    let result = plan.project(&raw, &ctx)?;
    assert!(
        result.candidate.is_none(),
        "invalid projection accepted: {source}"
    );
    assert_eq!(result.original, raw);
    assert_eq!(result.context, ctx);
    Ok(())
}

fn risk(class: &str, uid: u64) -> Result<(), Error> {
    let plan = ConversionPlan::load(
        &Catalogue::load(&root())?,
        &format!("ocsf.{class}.risk_alert"),
    )?;
    assert_eq!(plan.identity().source.class_uid, uid);
    let activities: &[u64] = if uid == 2006 {
        &[0, 1, 2, 3, 4, 99]
    } else {
        &[0, 1, 2, 3, 99]
    };
    assert_eq!(
        plan.routes()
            .iter()
            .map(|r| r.source_activities.len())
            .sum::<usize>(),
        activities.len()
    );
    for &activity in activities {
        let context = fixture::context(class, activity);
        let base = json!({"class_uid":uid,"activity_id":activity});
        accept(&plan, &base, &context, &context)?;
        for (code, caption, value) in [
            (0, "Info", "info"),
            (1, "Low", "low"),
            (2, "Medium", "medium"),
            (3, "High", "high"),
            (4, "Critical", "critical"),
        ] {
            for label in [None, Some(caption)] {
                for alert in [None, Some(false), Some(true)] {
                    let mut raw = base.clone();
                    raw["risk_level_id"] = json!(code);
                    let mut expected = context.clone();
                    expected["event"]["ecspect"]["security_control"] = json!({"risk_level":value});
                    if let Some(label) = label {
                        raw["risk_level"] = json!(label);
                        expected["event"]["ecspect"]["security_control"]["risk_level_label"] =
                            json!(label);
                    }
                    if let Some(alert) = alert {
                        raw["is_alert"] = json!(alert);
                        expected["event"]["ecspect"]["security_control"]["is_alert"] = json!(alert);
                    }
                    accept(&plan, &raw, &context, &expected)?;
                }
            }
        }
        for code in [None, Some(99)] {
            let mut raw = base.clone();
            raw["risk_level"] = json!("Provider risk");
            let mut expected = context.clone();
            expected["event"]["ecspect"]["security_control"] =
                json!({"risk_level_label":"Provider risk"});
            if let Some(code) = code {
                raw["risk_level_id"] = json!(code);
                expected["event"]["ecspect"]["security_control"]["risk_unmapped_code"] =
                    json!(code);
            }
            accept(&plan, &raw, &context, &expected)?;
        }
        for alert in [false, true] {
            let mut raw = base.clone();
            raw["is_alert"] = json!(alert);
            let mut expected = context.clone();
            expected["event"]["ecspect"]["security_control"] = json!({"is_alert":alert});
            accept(&plan, &raw, &context, &expected)?;
        }
        for (field, value) in [
            ("risk_level_id", json!(null)),
            ("risk_level_id", json!(true)),
            ("risk_level_id", json!("0")),
            ("risk_level_id", json!(-1)),
            ("risk_level_id", json!(5)),
            ("risk_level_id", json!(0.5)),
            ("risk_level_id", json!(99)),
            ("risk_level", json!(null)),
            ("risk_level", json!([])),
            ("is_alert", json!(0)),
            ("is_alert", json!("false")),
            ("is_alert", json!(null)),
        ] {
            let mut raw = base.clone();
            raw[field] = value;
            refuse(&plan, &raw, &context)?;
        }
        for (code, label) in [(0, "Unknown"), (0, "Low"), (99, " ")] {
            let mut raw = base.clone();
            raw["risk_level_id"] = json!(code);
            raw["risk_level"] = json!(label);
            refuse(&plan, &raw, &context)?;
        }
        let mut raw = base.clone();
        raw["risk_level_id"] = json!(0);
        raw["is_alert"] = json!(true);
        let mut conflict = context.clone();
        conflict["event"]["ecspect"]["security_control"] = json!({"risk_level":"critical"});
        refuse(&plan, &raw, &conflict)?;
        conflict = context.clone();
        conflict["event"]["ecspect"]["security_control"] =
            json!({"risk_unmapped_code":99,"risk_level_label":"Provider risk"});
        refuse(&plan, &raw, &conflict)?;
        let mut foreign = context.clone();
        foreign["entity"]["sub_type"] = json!("foreign_finding");
        if (1..=4).contains(&activity) {
            refuse(&plan, &raw, &foreign)?;
        }
    }
    Ok(())
}

#[test]
fn legacy_risk_zero_is_info_and_alertability_is_not_classification() -> Result<(), Error> {
    risk("security_finding", 2001)
}
#[test]
fn detection_risk_zero_is_info_and_alertability_is_not_outcome() -> Result<(), Error> {
    risk("detection_finding", 2004)
}
#[test]
fn data_security_risk_keeps_suppress_and_explicit_alert_false() -> Result<(), Error> {
    risk("data_security_finding", 2006)
}

#[test]
fn legacy_state_zero_is_unknown_required_and_independent_of_activity() -> Result<(), Error> {
    let plan = ConversionPlan::load(
        &Catalogue::load(&root())?,
        "ocsf.security_finding.reported_state",
    )?;
    for activity in [0, 1, 2, 3, 99] {
        let context = fixture::context("security_finding", activity);
        let base = json!({"class_uid":2001,"activity_id":activity});
        refuse(&plan, &base, &context)?;
        for (code, label, value) in [
            (1, "New", "new"),
            (2, "In Progress", "in_progress"),
            (3, "Suppressed", "suppressed"),
            (4, "Resolved", "resolved"),
        ] {
            for caption in [None, Some(label)] {
                let mut raw = base.clone();
                raw["state_id"] = json!(code);
                let mut expected = context.clone();
                expected["ecspect"]["target"] = json!({"finding":{"status":value}});
                if let Some(label) = caption {
                    raw["state"] = json!(label);
                    expected["ecspect"]["target"]["finding"]["state_label"] = json!(label);
                }
                accept(&plan, &raw, &context, &expected)?;
            }
        }
        for (code, label) in [
            (0, None),
            (0, Some("Unknown")),
            (99, Some("Vendor lifecycle")),
        ] {
            let mut raw = base.clone();
            raw["state_id"] = json!(code);
            let mut expected = context.clone();
            expected["ecspect"]["target"] = json!({"finding":{"unmapped_state_code":code}});
            if let Some(label) = label {
                raw["state"] = json!(label);
                expected["ecspect"]["target"]["finding"]["state_label"] = json!(label);
            }
            accept(&plan, &raw, &context, &expected)?;
        }
        for value in [
            json!(null),
            json!(false),
            json!("0"),
            json!(-1),
            json!(5),
            json!(1.5),
            json!(99),
        ] {
            let mut raw = base.clone();
            raw["state_id"] = value;
            refuse(&plan, &raw, &context)?;
        }
        let mut raw = base.clone();
        raw["state"] = json!("New");
        refuse(&plan, &raw, &context)?;
        raw["state_id"] = json!(0);
        raw["state"] = json!("Info");
        refuse(&plan, &raw, &context)?;
        raw["state_id"] = json!(1);
        raw["state"] = json!("New");
        let mut conflict = context.clone();
        conflict["ecspect"]["target"] = json!({"finding":{"status":"resolved"}});
        refuse(&plan, &raw, &conflict)?;
    }
    Ok(())
}
