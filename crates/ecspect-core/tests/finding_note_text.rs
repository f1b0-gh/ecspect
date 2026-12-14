//! Source-owned notes preserve order and duplicate occurrences without extra references.
#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, RecordGroup},
};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};
#[path = "support/finding_context.rs"]
mod finding;

#[test]
fn source_owned_notes_do_not_require_a_redundant_reference_array() -> Result<(), Error> {
    let value = json!({"id":"notes", "meaning":"Preserve source-owned notes.",
        "source_object":"note", "target_owner":"event.ecspect.note_observation",
        "target_discriminator":"identity_binding", "fields":[{"source":"comment","target":"comment"}],
        "partitions":[{"source_path":"notes","tag":"contextual_note"}]});
    let group: RecordGroup = serde_json::from_value(value.clone())?;
    assert_eq!(group.owned_paths(), vec!["event.ecspect.note_observation"]);
    assert_eq!(serde_json::to_value(group)?, value);
    Ok(())
}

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
            .ok_or_else(|| Error::Invalid(format!("notes refused: {:?}", result.report)))?;
        assert_eq!(serde_json::from_str::<Value>(candidate)?, *expected);
        let replay = plan.project(&raw, candidate.as_bytes())?;
        assert_eq!(replay.candidate.as_deref(), Some(candidate));
        let report = serde_json::to_value(&result.report)?;
        // Source/target occurrence pointers remain in the conversion report;
        // no redundant reference field is generated in the event or report.
        assert!(!report.to_string().contains("reference_pointer"));
    } else {
        assert!(result.candidate.is_none(), "invalid note input accepted");
    }
    Ok(())
}

fn exercise(class: &str, uid: u64) -> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let start = Instant::now();
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, &format!("ocsf.{class}.note_text"))?;
    assert_eq!(plan.identity().source.class_uid, uid);
    let preparation = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let activities: &[u64] = if uid == 2006 {
        &[0, 1, 2, 3, 4, 99]
    } else {
        &[0, 1, 2, 3, 99]
    };
    let (mut accepted, mut refused) = (0, 0);
    for &activity in activities {
        let base = json!({"class_uid":uid,"activity_id":activity});
        let context = finding::context(class, activity);
        verify(&plan, &base, &context, Some(&context))?;
        accepted += 1;
        for notes in [
            json!([]),
            json!([{"comment":""}]),
            json!([{"comment":" \t ","title":"","uid":""}]),
            json!([{"comment":"ÉVALUÉ\n🦀","title":"Source title","uid":"note-A"}, {"comment":"second","uid":"B"}]),
            json!([{"comment":"same"},{"comment":"same"}]),
            json!([{"comment":"Long annotation 🦀\n".repeat(4_000),"title":"Long comment","uid":"A"}]),
        ] {
            let mut raw = base.clone();
            raw["notes"] = notes.clone();
            let mut expected = context.clone();
            let mut generated = notes
                .as_array()
                .ok_or_else(|| Error::Invalid("notes fixture".into()))?
                .clone();
            for note in &mut generated {
                note["identity_binding"] = json!("contextual_note");
            }
            expected["event"]["ecspect"]["note_observation"] = json!(generated);
            verify(&plan, &raw, &context, Some(&expected))?;
            accepted += 1;
            let mut conflict = context.clone();
            conflict["event"]["ecspect"]["note_observation"] =
                json!([{"identity_binding":"contextual_note","comment":"foreign existing note"}]);
            verify(&plan, &raw, &conflict, None)?;
            refused += 1;
        }
        for notes in [
            json!(null),
            json!({}),
            json!("text"),
            json!([null]),
            json!([{}]),
            json!([{"comment":null}]),
            json!([{"comment":4}]),
            json!([{"comment":"ok","title":true}]),
            json!([{"comment":"ok","uid":[]}]),
        ] {
            let mut raw = base.clone();
            raw["notes"] = notes;
            verify(&plan, &raw, &context, None)?;
            refused += 1;
        }
        let mut good = base.clone();
        good["notes"] = json!([{"comment":"first"},{"comment":"second"}]);
        let mut reordered = context.clone();
        reordered["event"]["ecspect"]["note_observation"] = json!([
            {"identity_binding":"contextual_note","comment":"second"},
            {"identity_binding":"contextual_note","comment":"first"}]);
        verify(&plan, &good, &reordered, None)?;
        refused += 1;
        let mut foreign = good.clone();
        foreign["class_uid"] = json!(1001);
        verify(&plan, &foreign, &context, None)?;
        refused += 1;
        let mut extras = base.clone();
        extras["notes"] = json!([{"comment":"kept","owner":{"name":"alice"},"created_time":42}]);
        let extra_bytes = serde_json::to_vec(&extras)?;
        let context_bytes = serde_json::to_vec(&context)?;
        let result = plan.project(&extra_bytes, &context_bytes)?;
        assert!(result.candidate.is_some());
        let report = serde_json::to_value(result.report)?;
        let text = report.to_string();
        assert!(text.contains("/notes/0/owner"));
        let candidate: Value = serde_json::from_str(
            result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid("missing note candidate".into()))?,
        )?;
        assert_eq!(
            candidate["event"]["ecspect"]["note_observation"][0]["created_time_millis"],
            42
        );
        accepted += 1;
    }
    assert_eq!(accepted, activities.len() * 8);
    assert_eq!(refused, activities.len() * 17);
    eprintln!(
        "note_text {class}: preparation_seconds={preparation:.3} assertions_seconds={:.3} accepted={accepted} refused={refused}",
        start.elapsed().as_secs_f64()
    );
    Ok(())
}
macro_rules! cases {($($class:ident => $uid:literal),+ $(,)?) => {$(#[test] fn $class() -> Result<(),Error> {exercise(stringify!($class),$uid)})+};}
cases! {vulnerability_finding=>2002,compliance_finding=>2003,detection_finding=>2004,incident_finding=>2005,data_security_finding=>2006,application_security_posture_finding=>2007,iam_analysis_finding=>2008}
