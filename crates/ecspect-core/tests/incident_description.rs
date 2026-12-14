//! Incident summary is independent of source payload, annotation and event reason.
#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};
#[path = "support/finding_context.rs"]
mod finding;

#[test]
fn incident_description_preserves_exact_text_and_refuses_conflicting_context() -> Result<(), Error>
{
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let started = Instant::now();
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.incident_finding.description",
    )?;
    eprintln!("preparation_seconds={:.3}", started.elapsed().as_secs_f64());
    for activity in [1, 0, 99, 2, 3] {
        verify(&plan, activity)?;
    }
    Ok(())
}

fn refused(plan: &ConversionPlan, source: &Value, context: &Value) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    let supplied = serde_json::to_vec(context)?;
    let result = plan.project(&raw, &supplied)?;
    assert!(
        result.candidate.is_none(),
        "invalid projection accepted: {source} {context}"
    );
    assert_eq!(result.original, raw);
    assert_eq!(result.context, supplied);
    Ok(())
}

fn verify(plan: &ConversionPlan, activity: u64) -> Result<(), Error> {
    let mut context = finding::context("incident_finding", activity);
    context["message"] = json!("Original vendor payload");
    context["event"]["reason"] = json!("Independent disposition reason");
    context["event"]["ecspect"]["finding_context"]["comment"] = json!("Operator annotation");
    context["event"]["ecspect"]["note_observation"] = json!([
        {"identity_binding":"contextual_note","comment":"Separate contextual note","uid":"note-1"}
    ]);
    let supplied = serde_json::to_vec(&context)?;
    let long = "É 🦀 Σ\n".repeat(8_000);
    let mut accepted = 0;
    let mut rejected = 0;
    for text in ["", "Incident summary", " \tÉ 🦀 Σ\n ", long.as_str()] {
        let source = json!({"class_uid":2005,"activity_id":activity,"desc":text});
        let raw = serde_json::to_vec(&source)?;
        let result = plan.project(&raw, &supplied)?;
        let candidate = result.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!("incident description refused: {:?}", result.report))
        })?;
        let mut expected = context.clone();
        expected["ecspect"]["target"] = json!({"finding":{"description":text}});
        assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
        assert_eq!(result.original, raw);
        assert_eq!(result.context, supplied);
        assert!(!result.report.complete_source_conversion);
        assert!(candidate.contains("9007199254740993"));
        assert_eq!(
            plan.project(&raw, candidate.as_bytes())?
                .candidate
                .as_deref(),
            Some(candidate)
        );
        accepted += 1;
        expected["ecspect"]["target"]["finding"]["description"] = json!("Conflicting description");
        refused(plan, &source, &expected)?;
        rejected += 1;
    }
    let absent = json!({"class_uid":2005,"activity_id":activity});
    let raw = serde_json::to_vec(&absent)?;
    let result = plan.project(&raw, &supplied)?;
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid("absent description refused".into()))?;
    assert_eq!(serde_json::from_str::<Value>(candidate)?, context);
    assert_eq!(
        plan.project(&raw, candidate.as_bytes())?
            .candidate
            .as_deref(),
        Some(candidate)
    );
    assert!(!result.report.complete_source_conversion);
    accepted += 1;
    let mut managed_without_source = context.clone();
    managed_without_source["ecspect"]["target"] = json!({"finding":{"description":"Unjustified"}});
    refused(plan, &absent, &managed_without_source)?;
    rejected += 1;
    for value in [
        json!(null),
        json!(false),
        json!(1),
        json!([]),
        json!({}),
        json!(["text"]),
    ] {
        refused(
            plan,
            &json!({"class_uid":2005,"activity_id":activity,"desc":value}),
            &context,
        )?;
        rejected += 1;
    }
    let source = json!({"class_uid":2005,"activity_id":activity,"desc":"Valid summary"});
    for (path, value) in [
        ("/entity/sub_type", json!("detection_finding")),
        ("/entity/sub_type", Value::Null),
        (
            "/event/ecspect/finding_context/source_family",
            json!("primary"),
        ),
        ("/event/ecspect/finding_context/source_family", Value::Null),
        ("/event/dataset", json!(false)),
    ] {
        let mut bad = context.clone();
        *bad.pointer_mut(path)
            .ok_or_else(|| Error::Invalid("fixture pointer missing".into()))? = value;
        refused(plan, &source, &bad)?;
        rejected += 1;
    }
    for (key, value) in [("class_uid", 2004), ("activity_id", 4)] {
        let mut bad = source.clone();
        bad[key] = json!(value);
        refused(plan, &bad, &context)?;
        rejected += 1;
    }
    eprintln!(
        "incident_description: activity={activity} accepted={accepted} replayed={accepted} refused={rejected}"
    );
    Ok(())
}
