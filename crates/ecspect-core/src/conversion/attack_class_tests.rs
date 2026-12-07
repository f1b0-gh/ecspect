//! Full-event, independent expectations for the reviewed direct attack owners.
use super::*;
use serde_json::{Value, json};

#[test]
fn reviewed_class_routes_preserve_complete_attack_occurrences() -> Result<(), Error> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/attack-class-routes/cases.json"
    ))?;
    let mut ids = BTreeSet::new();
    for case in &cases {
        ids.insert(case["id"].as_str().ok_or_else(|| invalid("case ID"))?);
    }
    assert_eq!(ids.len(), 28);
    assert_eq!(cases.len(), 126);
    let ids: Vec<_> = ids.into_iter().collect();
    let mut checked = 0;
    let mut scalar_refusals = 0;
    for batch in ids.chunks(4) {
        eprintln!("PREPARE {batch:?}");
        let plans = registry::load_many(&catalogue, batch)?;
        for plan in plans {
            eprintln!("PLAN {}", plan.identity().id);
            for case in cases.iter().filter(|c| c["id"] == plan.identity().id) {
                let source = serde_json::to_vec(&case["source"])?;
                let context = serde_json::to_vec(&case["context"])?;
                let result = plan.project(&source, &context)?;
                assert_eq!(result.original, source);
                assert_eq!(result.context, context);
                let candidate = result.candidate.as_deref().ok_or_else(|| {
                    invalid(format!(
                        "{} activity {}: {:?}",
                        plan.identity().id,
                        case["activity"],
                        result.report
                    ))
                })?;
                assert_eq!(
                    serde_json::from_str::<Value>(candidate)?,
                    case["expected"],
                    "{} activity {}",
                    plan.identity().id,
                    case["activity"]
                );
                assert!(
                    result
                        .report
                        .target_validation
                        .as_ref()
                        .is_some_and(|v| v.structure_valid())
                );
                assert!(!result.report.complete_source_conversion);
                assert_eq!(result.report.source_owned_groups.len(), 1);
                assert_eq!(result.report.source_owned_groups[0].fields.len(), 68);
                assert!(
                    !result
                        .report
                        .unconverted_source_attributes
                        .iter()
                        .any(|v| v == "attacks")
                );
                assert_eq!(
                    plan.project(&source, candidate.as_bytes())?
                        .candidate
                        .as_deref(),
                    Some(candidate)
                );
                let absent = serde_json::to_vec(&case["source_header"])?;
                let absent_result = plan.project(&absent, &context)?;
                let absent_candidate = absent_result
                    .candidate
                    .ok_or_else(|| invalid("absent source refused"))?;
                assert_eq!(
                    serde_json::from_str::<Value>(&absent_candidate)?,
                    case["context"]
                );
                assert!(!absent_result.report.source_owned_groups[0].present);
                for bad in [Value::Null, json!([{"tactic":{"uid_numeric":1}}])] {
                    let mut invalid_source = case["source"].clone();
                    invalid_source["attacks"] = bad;
                    let raw = serde_json::to_vec(&invalid_source)?;
                    let refusal = plan.project(&raw, &context)?;
                    assert!(refusal.candidate.is_none());
                    assert_eq!(refusal.original, raw);
                    assert_eq!(refusal.context, context);
                    assert_eq!(refusal.report.refused_source_owned_group, Some("attacks"));
                }
                if !case["scalar_url_context"].is_null() {
                    let scalar = serde_json::to_vec(&case["scalar_url_context"])?;
                    let refusal = plan.project(&source, &scalar)?;
                    assert!(
                        refusal.candidate.is_none(),
                        "must not relocate an independently owned scalar URL"
                    );
                    assert_eq!(refusal.context, scalar);
                    assert_eq!(refusal.original, source);
                    scalar_refusals += 1;
                }
                checked += 1;
                eprintln!("PASS {} {}", plan.identity().id, case["activity"]);
            }
        }
    }
    assert_eq!(checked, 126);
    assert_eq!(scalar_refusals, 3);
    Ok(())
}
