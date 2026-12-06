//! A finding-level comment is not a note, an event reason or an actor assertion.
use super::{finding_test_context as fixture, registry};
use crate::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};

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
        let candidate = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("comment refused: {:?}", result.report)))?;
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
            "unexpected conversion: {source}"
        );
    }
    Ok(())
}
fn run(classes: &[(&str, u64)]) -> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let ids: Vec<_> = classes
        .iter()
        .map(|(class, _)| format!("ocsf.{class}.legacy_comment"))
        .collect();
    let started = Instant::now();
    let plans = registry::load_many(
        &Catalogue::load(&root)?,
        &ids.iter().map(String::as_str).collect::<Vec<_>>(),
    )?;
    eprintln!("preparation_seconds={:.3}", started.elapsed().as_secs_f64());
    let assertions = Instant::now();
    for (plan, (class, uid)) in plans.iter().zip(classes) {
        assert_eq!(plan.identity().source.class_uid, *uid);
        assert_eq!(
            plan.rules()
                .iter()
                .flat_map(|r| r.targets())
                .collect::<Vec<_>>(),
            [("event.ecspect.finding_context.comment", "wildcard")]
        );
        let activities: &[u64] = if *uid == 2006 {
            &[0, 1, 2, 3, 4, 99]
        } else {
            &[0, 1, 2, 3, 99]
        };
        let long = "Commentaire 🦀\n".repeat(4000);
        let mut accepted = 0;
        let mut refused = 0;
        for &activity in activities {
            let mut context = fixture::context(class, activity);
            context["event"]["reason"] = json!("independent detector reason");
            context["event"]["ecspect"]["note_observation"] = json!([{"identity_binding":"contextual_note","comment":"separate note","uid":"note-1"}]);
            let source = json!({"class_uid":uid,"activity_id":activity,"notes":[{"comment":"another source note"}]});
            verify(plan, &source, &context, Some(&context))?;
            accepted += 1;
            for text in ["", " \t ", "Case Élevé\nquote \" and 🦀", long.as_str()] {
                let mut source = source.clone();
                source["comment"] = json!(text);
                let mut expected = context.clone();
                expected["event"]["ecspect"]["finding_context"]["comment"] = json!(text);
                verify(plan, &source, &context, Some(&expected))?;
                accepted += 1;
                let mut conflict = context.clone();
                conflict["event"]["ecspect"]["finding_context"]["comment"] = json!("different");
                verify(plan, &source, &conflict, None)?;
                refused += 1;
            }
            for bad in [
                Value::Null,
                json!(false),
                json!(1),
                json!([]),
                json!({}),
                json!(["text"]),
            ] {
                let mut bad_source = source.clone();
                bad_source["comment"] = bad;
                verify(plan, &bad_source, &context, None)?;
                refused += 1;
            }
        }
        let context = fixture::context(class, 1);
        for bad in [json!(uid + 10000), json!(uid.to_string())] {
            verify(
                plan,
                &json!({"class_uid":bad,"activity_id":1,"comment":"x"}),
                &context,
                None,
            )?;
            refused += 1;
        }
        for bad in [json!(77), Value::Null, json!("1"), json!(-1)] {
            verify(
                plan,
                &json!({"class_uid":uid,"activity_id":bad,"comment":"x"}),
                &context,
                None,
            )?;
            refused += 1;
        }
        eprintln!("{class}: accepted={accepted} replayed={accepted} refused={refused}");
    }
    eprintln!(
        "assertion_seconds={:.3}",
        assertions.elapsed().as_secs_f64()
    );
    Ok(())
}
#[test]
fn legacy_comment_primary_finding_routes() -> Result<(), Error> {
    run(&[
        ("vulnerability_finding", 2002),
        ("compliance_finding", 2003),
        ("detection_finding", 2004),
    ])
}
#[test]
fn legacy_comment_incident_data_application_identity_routes() -> Result<(), Error> {
    run(&[
        ("incident_finding", 2005),
        ("data_security_finding", 2006),
        ("application_security_posture_finding", 2007),
        ("iam_analysis_finding", 2008),
    ])
}
