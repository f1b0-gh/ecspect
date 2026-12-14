//! All finding note routes preserve temporal representations on distinct occurrences.
use super::{finding_test_context as fixture, registry};
use crate::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};

fn project(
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
            .ok_or_else(|| Error::Invalid(format!("note times refused: {:?}", result.report)))?;
        assert_eq!(serde_json::from_str::<Value>(candidate)?, *expected);
        assert_eq!(
            plan.project(&source, candidate.as_bytes())?
                .candidate
                .as_deref(),
            Some(candidate)
        );
        let group = &result.report.record_groups[0];
        assert!(
            !group
                .unconverted_source_paths
                .iter()
                .any(|p| p.ends_with("_time") || p.ends_with("_time_dt"))
        );
    } else {
        assert!(
            result.candidate.is_none(),
            "bad temporal input was accepted: {raw}"
        );
    }
    Ok(())
}
fn check(plan: &ConversionPlan, class: &str, uid: u64) -> Result<(), Error> {
    let activities: &[u64] = if uid == 2006 {
        &[0, 1, 2, 3, 4, 99]
    } else {
        &[0, 1, 2, 3, 99]
    };
    let mut accepted = 0;
    let mut refused = 0;
    for &activity in activities {
        let context = fixture::context(class, activity);
        for (epoch, text) in [
            (Some(1001), None),
            (None, Some("1970-01-01T01:00:01.001+01:00")),
            (Some(1001), Some("1970-01-01T00:00:01.001000Z")),
            (Some(-1), Some("1969-12-31T23:59:59.999Z")),
            (Some(0), None),
        ] {
            let mut note =
                json!({"comment":"same note","uid":"duplicate","owner":{"name":"alice"}});
            let mut target = json!({"identity_binding":"contextual_note","comment":"same note","uid":"duplicate"});
            for (source, destination) in [
                ("created_time", "created_time_millis"),
                ("modified_time", "modified_time_millis"),
            ] {
                if let Some(epoch) = epoch {
                    note[source] = json!(epoch);
                    target[destination] = json!(epoch);
                }
                if let Some(text) = text {
                    note[format!("{source}_dt")] = json!(text);
                    target[format!("{source}_dt")] = json!(text);
                }
            }
            let raw = json!({"class_uid":uid,"activity_id":activity,"notes":[note.clone(),note]});
            let mut expected = context.clone();
            expected["event"]["ecspect"]["note_observation"] = json!([target.clone(), target]);
            project(plan, &raw, &context, Some(&expected))?;
            accepted += 1;
            let mut conflict = expected.clone();
            conflict["event"]["ecspect"]["note_observation"][1]["created_time_millis"] =
                json!(9999);
            project(plan, &raw, &conflict, None)?;
            refused += 1;
        }
        // Missing/empty collections and absent times remain distinct.
        project(
            plan,
            &json!({"class_uid":uid,"activity_id":activity}),
            &context,
            Some(&context),
        )?;
        accepted += 1;
        for notes in [json!([]), json!([{"comment":"no instant"}])] {
            let raw = json!({"class_uid":uid,"activity_id":activity,"notes":notes});
            let mut expected = context.clone();
            expected["event"]["ecspect"]["note_observation"] = if notes == json!([]) {
                json!([])
            } else {
                json!([{"identity_binding":"contextual_note","comment":"no instant"}])
            };
            project(plan, &raw, &context, Some(&expected))?;
            accepted += 1;
        }
        for prefix in ["created_time", "modified_time"] {
            for bad in [
                Value::Null,
                json!(true),
                json!("1"),
                json!(1.1),
                json!([]),
                json!(i64::MAX),
            ] {
                let mut note = json!({"comment":"bad"});
                note[prefix] = bad;
                let raw = json!({"class_uid":uid,"activity_id":activity,"notes":[{"comment":"valid first","created_time":0},note]});
                project(plan, &raw, &context, None)?;
                refused += 1;
            }
            for bad in [
                Value::Null,
                json!(1),
                json!(""),
                json!("2026-02-30T00:00:00Z"),
                json!("1970-01-01T00:00:00.0001Z"),
                json!("1970-01-01T00:00:00-00:00"),
                json!("1970-01-01T00:00:60Z"),
                json!("1970-01-01T00:00:00"),
            ] {
                let mut note = json!({"comment":"bad"});
                note[format!("{prefix}_dt")] = bad;
                project(
                    plan,
                    &json!({"class_uid":uid,"activity_id":activity,"notes":[note]}),
                    &context,
                    None,
                )?;
                refused += 1;
            }
            let mut note = json!({"comment":"mismatch"});
            note[prefix] = json!(0);
            note[format!("{prefix}_dt")] = json!("1970-01-01T00:00:00.001Z");
            project(
                plan,
                &json!({"class_uid":uid,"activity_id":activity,"notes":[note]}),
                &context,
                None,
            )?;
            refused += 1;
        }
    }
    eprintln!("{class}: accepted={accepted} replayed={accepted} refused={refused}");
    Ok(())
}
fn run(classes: &[(&str, u64)]) -> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let ids: Vec<_> = classes
        .iter()
        .map(|(class, _)| format!("ocsf.{class}.note_text"))
        .collect();
    let start = Instant::now();
    let plans = registry::load_many(
        &Catalogue::load(&root)?,
        &ids.iter().map(String::as_str).collect::<Vec<_>>(),
    )?;
    eprintln!("preparation_seconds={:.3}", start.elapsed().as_secs_f64());
    let start = Instant::now();
    for (plan, (class, uid)) in plans.iter().zip(classes) {
        check(plan, class, *uid)?;
    }
    eprintln!("assertion_seconds={:.3}", start.elapsed().as_secs_f64());
    Ok(())
}
#[test]
fn owned_note_times_primary_finding_routes() -> Result<(), Error> {
    run(&[
        ("vulnerability_finding", 2002),
        ("compliance_finding", 2003),
        ("detection_finding", 2004),
        ("data_security_finding", 2006),
    ])
}
#[test]
fn owned_note_times_application_identity_incident_routes() -> Result<(), Error> {
    run(&[
        ("application_security_posture_finding", 2007),
        ("iam_analysis_finding", 2008),
        ("incident_finding", 2005),
    ])
}
