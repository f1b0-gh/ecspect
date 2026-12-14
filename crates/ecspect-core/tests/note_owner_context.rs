//! Native owner association oracle, separate from source-to-target generation.
#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};
#[path = "support/finding_context.rs"]
mod finding;

#[test]
fn contextual_note_owners_preserve_distinct_occurrences_and_refuse_cross_links() -> Result<(), Error>
{
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let started = Instant::now();
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.detection_finding.legacy_comment",
    )?;
    eprintln!("preparation_seconds={:.3}", started.elapsed().as_secs_f64());
    for activity in [1, 0, 99, 2, 3] {
        verify(&plan, activity)?;
    }
    Ok(())
}

fn verify(plan: &ConversionPlan, activity: u64) -> Result<(), Error> {
    let source = json!({"class_uid":2004,"activity_id":activity});
    let raw = serde_json::to_vec(&source)?;
    let mut context = finding::context("detection_finding", activity);
    context["related"] = json!({"user":["owner-a","alice","owner-b","bob"]});
    context["event"]["ecspect"]["note_observation"] = json!([
        {"identity_binding":"contextual_note","comment":"same","uid":"duplicate","owner_ref":"/event/ecspect/user_source_observation/0"},
        {"identity_binding":"contextual_note","comment":"same","uid":"duplicate","owner_ref":"/event/ecspect/user_source_observation/1"}
    ]);
    context["event"]["ecspect"]["user_source_observation"] = json!([
        {"context":"note_owner","parent_ref":"/event/ecspect/note_observation/0","user":{"binding":"observed_identifiers","uid_ref":"/related/user/0","name_ref":"/related/user/1"}},
        {"context":"note_owner","parent_ref":"/event/ecspect/note_observation/1","user":{"binding":"observed_identifiers","uid_ref":"/related/user/2","name_ref":"/related/user/3"}}
    ]);
    let serialized = serde_json::to_vec(&context)?;
    let result = plan.project(&raw, &serialized)?;
    let candidate = result.candidate.as_deref().ok_or_else(|| {
        Error::Invalid(format!("native owner oracle refused: {:?}", result.report))
    })?;
    assert_eq!(serde_json::from_str::<Value>(candidate)?, context);
    assert_eq!(result.original, raw);
    assert_eq!(result.context, serialized);
    assert!(!result.report.complete_source_conversion);
    assert_eq!(
        plan.project(&raw, candidate.as_bytes())?
            .candidate
            .as_deref(),
        Some(candidate)
    );
    let assertions = Instant::now();
    for (path, value) in [
        (
            "/event/ecspect/user_source_observation/1/parent_ref",
            json!("/event/ecspect/note_observation/0"),
        ),
        (
            "/event/ecspect/note_observation/1/owner_ref",
            json!("/event/ecspect/user_source_observation/0"),
        ),
        (
            "/event/ecspect/note_observation/1/owner_ref",
            json!("/event/ecspect/user_source_observation/2"),
        ),
        (
            "/event/ecspect/user_source_observation/1/context",
            json!("file_owner"),
        ),
        (
            "/event/ecspect/user_source_observation/1/user/binding",
            json!("native_user"),
        ),
        (
            "/event/ecspect/user_source_observation/1/user/uid_ref",
            json!("/related/user/99"),
        ),
        (
            "/event/ecspect/user_source_observation/1/user/name_ref",
            json!("/event/action"),
        ),
        (
            "/event/ecspect/user_source_observation/1/parent_ref",
            Value::Null,
        ),
    ] {
        let mut bad = context.clone();
        *bad.pointer_mut(path)
            .ok_or_else(|| Error::Invalid("fixture pointer missing".into()))? = value;
        let bad_bytes = serde_json::to_vec(&bad)?;
        let result = plan.project(&raw, &bad_bytes)?;
        assert!(
            result.candidate.is_none(),
            "invalid owner association accepted: {bad}"
        );
    }
    for kind in 0..3 {
        let mut bad = context.clone();
        match kind {
            0 => {
                bad["event"]["ecspect"]["note_observation"][1]
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("note fixture missing".into()))?
                    .remove("owner_ref");
            }
            1 => bad["event"]["ecspect"]["note_observation"] = json!([]),
            _ => {
                let orphan = bad["event"]["ecspect"]["user_source_observation"][1].clone();
                bad["event"]["ecspect"]["user_source_observation"]
                    .as_array_mut()
                    .ok_or_else(|| Error::Invalid("user fixture missing".into()))?
                    .push(orphan);
            }
        }
        let bad_bytes = serde_json::to_vec(&bad)?;
        assert!(
            plan.project(&raw, &bad_bytes)?.candidate.is_none(),
            "orphan accepted: {bad}"
        );
    }
    eprintln!(
        "owner_context: activity={activity} accepted=1 replayed=1 refused=11 assertion_seconds={:.3}",
        assertions.elapsed().as_secs_f64()
    );
    Ok(())
}
