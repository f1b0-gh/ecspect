//! A reported impact score is bounded, independent of the categorical level.
use super::finding_test_context as fixture;
use crate::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, registry},
};
use serde_json::{Value, json};
use std::path::PathBuf;

fn verify(plan: &ConversionPlan, raw: &Value, ctx: &Value, expected: &Value) -> Result<(), Error> {
    let source = serde_json::to_vec(raw)?;
    let context = serde_json::to_vec(ctx)?;
    let result = plan.project(&source, &context)?;
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid(format!("impact score refused: {:?}", result.report)))?;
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
        let base = json!({"class_uid":uid,"activity_id":activity});
        verify(plan, &base, &ctx, &ctx)?;
        for score in [0, 1, 50, 99, 100] {
            let mut raw = base.clone();
            raw["impact_score"] = json!(score);
            let mut expected = ctx.clone();
            expected["event"]["ecspect"]["finding_context"]["impact_score"] = json!(score);
            verify(plan, &raw, &ctx, &expected)?;
        }
        for value in [
            Value::Null,
            json!(true),
            json!("50"),
            json!(-1),
            json!(101),
            json!(i64::MAX),
            json!(1.5),
            json!([]),
        ] {
            let mut raw = base.clone();
            raw["impact_score"] = value;
            assert!(
                plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&ctx)?)?
                    .candidate
                    .is_none(),
                "bad score must be refused atomically"
            );
        }
        for (code, caption, level) in [
            (1, "Low", "low"),
            (2, "Medium", "medium"),
            (3, "High", "high"),
            (4, "Critical", "critical"),
        ] {
            let mut raw = base.clone();
            raw["impact_id"] = json!(code);
            raw["impact"] = json!(caption);
            let mut expected = ctx.clone();
            expected["event"]["ecspect"]["finding_context"]["impact_level"] = json!(level);
            expected["event"]["ecspect"]["finding_context"]["impact_label"] = json!(caption);
            // A level does not synthesize a numeric score.
            verify(plan, &raw, &ctx, &expected)?;
            raw["impact_score"] = json!(0);
            expected["event"]["ecspect"]["finding_context"]["impact_score"] = json!(0);
            verify(plan, &raw, &ctx, &expected)?;
        }
        let mut raw = base.clone();
        raw["impact_id"] = json!(99);
        raw["impact"] = json!("Vendor impact");
        raw["impact_score"] = json!(100);
        let mut expected = ctx.clone();
        expected["event"]["ecspect"]["finding_context"]["unmapped_impact_code"] = json!(99);
        expected["event"]["ecspect"]["finding_context"]["impact_label"] = json!("Vendor impact");
        expected["event"]["ecspect"]["finding_context"]["impact_score"] = json!(100);
        verify(plan, &raw, &ctx, &expected)?;
        let mut conflict = ctx.clone();
        conflict["event"]["ecspect"]["finding_context"]["impact_score"] = json!(42);
        assert!(
            plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&conflict)?)?
                .candidate
                .is_none()
        );
        let mut decimal = ctx.clone();
        decimal["event"]["ecspect"]["finding_context"]["impact_score_decimal"] = json!("100");
        assert!(
            plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&decimal)?)?
                .candidate
                .is_none()
        );
        for score in [-1, 101] {
            let mut invalid = ctx.clone();
            invalid["event"]["ecspect"]["finding_context"]["impact_score"] = json!(score);
            assert!(
                plan.project(&serde_json::to_vec(&base)?, &serde_json::to_vec(&invalid)?)?
                    .candidate
                    .is_none(),
                "the selected profile also validates supplied context"
            );
        }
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
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let ids: Vec<_> = classes
        .iter()
        .map(|(class, _)| format!("ocsf.{class}.impact"))
        .collect();
    let began = std::time::Instant::now();
    let plans = registry::load_many(
        &Catalogue::load(&root)?,
        &ids.iter().map(String::as_str).collect::<Vec<_>>(),
    )?;
    println!(
        "{} plans prepared in {:.3}s",
        plans.len(),
        began.elapsed().as_secs_f64()
    );
    assert_eq!(plans.len(), classes.len());
    let began = std::time::Instant::now();
    for (plan, (class, uid)) in plans.iter().zip(classes) {
        check(plan, class, *uid)?;
    }
    println!(
        "{} classes checked in {:.3}s",
        classes.len(),
        began.elapsed().as_secs_f64()
    );
    Ok(())
}

#[test]
fn reported_impact_score_legacy_and_primary() -> Result<(), Error> {
    run(&[
        ("security_finding", 2001),
        ("vulnerability_finding", 2002),
        ("compliance_finding", 2003),
        ("detection_finding", 2004),
    ])
}

#[test]
fn reported_impact_score_incident_data_application_identity() -> Result<(), Error> {
    run(&[
        ("incident_finding", 2005),
        ("data_security_finding", 2006),
        ("application_security_posture_finding", 2007),
        ("iam_analysis_finding", 2008),
    ])
}
