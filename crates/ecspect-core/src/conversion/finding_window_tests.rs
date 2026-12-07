//! Reported contributing-event times must not replace finding or collection time.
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
    let candidate = result.candidate.as_deref().ok_or_else(|| {
        Error::Invalid(format!("contributing times refused: {:?}", result.report))
    })?;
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
        let mut ctx = fixture::context(class, activity);
        ctx["event"]["created"] = json!("2026-11-20T12:01:00Z");
        ctx["event"]["ingested"] = json!("2026-11-20T12:02:00Z");
        ctx["ecspect"]["target"]["finding"]["created_at"] = json!("2026-11-20T11:59:00Z");
        let base = json!({"class_uid":uid,"activity_id":activity,"time":9000});
        verify(plan, &base, &ctx, &ctx)?;
        for (field, target) in [("start_time", "first_seen"), ("end_time", "last_seen")] {
            for (epoch, text, canonical) in [
                (Some(1001), None, "1970-01-01T00:00:01.001Z"),
                (
                    None,
                    Some("1970-01-01T01:00:01.001+01:00"),
                    "1970-01-01T00:00:01.001Z",
                ),
                (
                    Some(1001),
                    Some("1970-01-01T01:00:01.001+01:00"),
                    "1970-01-01T00:00:01.001Z",
                ),
                (
                    Some(-1),
                    Some("1969-12-31T23:59:59.999Z"),
                    "1969-12-31T23:59:59.999Z",
                ),
                (Some(0), None, "1970-01-01T00:00:00.000Z"),
            ] {
                let mut raw = base.clone();
                if let Some(epoch) = epoch {
                    raw[field] = json!(epoch);
                }
                if let Some(text) = text {
                    raw[format!("{field}_dt")] = json!(text);
                }
                let mut expected = ctx.clone();
                expected["ecspect"]["target"]["finding"][target] = json!(canonical);
                verify(plan, &raw, &ctx, &expected)?;
            }
            for value in [
                Value::Null,
                json!(true),
                json!("1001"),
                json!(1.5),
                json!([]),
                json!(i64::MAX),
            ] {
                let mut raw = base.clone();
                raw[field] = value;
                assert!(
                    plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&ctx)?)?
                        .candidate
                        .is_none()
                );
            }
            for value in [
                Value::Null,
                json!(true),
                json!(1001),
                json!("not-a-time"),
                json!("1970-01-01T00:00:01.002Z"),
            ] {
                let mut raw = base.clone();
                raw[field] = json!(1001);
                raw[format!("{field}_dt")] = value;
                assert!(
                    plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&ctx)?)?
                        .candidate
                        .is_none()
                );
            }
            let mut raw = base.clone();
            raw[field] = json!(1001);
            let mut conflict = ctx.clone();
            conflict["ecspect"]["target"]["finding"][target] = json!("1970-01-01T00:00:00Z");
            assert!(
                plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&conflict)?)?
                    .candidate
                    .is_none()
            );
        }
        let mut raw = base.clone();
        raw["start_time"] = json!(1000);
        raw["end_time_dt"] = json!("1970-01-01T00:00:02Z");
        let mut expected = ctx.clone();
        expected["ecspect"]["target"]["finding"]["first_seen"] = json!("1970-01-01T00:00:01.000Z");
        expected["ecspect"]["target"]["finding"]["last_seen"] = json!("1970-01-01T00:00:02.000Z");
        verify(plan, &raw, &ctx, &expected)?;
        // A bad second pair must not publish a candidate containing the first.
        raw["end_time"] = json!(3000);
        assert!(
            plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&ctx)?)?
                .candidate
                .is_none()
        );
        raw = base.clone();
        raw["class_uid"] = json!(9999);
        assert!(
            plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&ctx)?)?
                .candidate
                .is_none()
        );
        if (1..=4).contains(&activity) {
            let mut foreign = ctx.clone();
            foreign["entity"]["sub_type"] = json!("foreign_finding");
            assert!(
                plan.project(&serde_json::to_vec(&base)?, &serde_json::to_vec(&foreign)?)?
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
        .map(|(class, _)| format!("ocsf.{class}.contributing_times"))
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
fn contributing_times_application_identity_incident() -> Result<(), Error> {
    run(&[
        ("application_security_posture_finding", 2007),
        ("iam_analysis_finding", 2008),
        ("incident_finding", 2005),
    ])
}

#[test]
fn contributing_times_primary_findings() -> Result<(), Error> {
    run(&[
        ("vulnerability_finding", 2002),
        ("compliance_finding", 2003),
        ("detection_finding", 2004),
        ("data_security_finding", 2006),
    ])
}
