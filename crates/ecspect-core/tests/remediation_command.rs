//! Independent exact command identifiers; no inferred scan/process/event identity.
#![forbid(unsafe_code)]
use ecspect_core::{
    catalogue::Catalogue,
    conversion::{ConversionPlan, Effect, Refusal},
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::PathBuf,
};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

fn inputs() -> TestResult<(PathBuf, Vec<Value>)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/remediation-command/cases.json"),
    )?)?;
    Ok((root, cases))
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect()
}

#[test]
fn command_uid_matches_independent_expected_events() -> TestResult {
    let (root, cases) = inputs()?;
    assert_eq!(cases.len(), 64);
    let catalogue = Catalogue::load(&root)?;
    let ids = cases
        .iter()
        .map(|c| c["id"].as_str().ok_or("case ID missing"))
        .collect::<Result<BTreeSet<_>, _>>()?
        .into_iter()
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 4);
    let plans = ConversionPlan::load_many(&catalogue, &ids)?;
    assert_eq!(plans.len(), 4);
    let mut natives = BTreeMap::new();
    // Validate independently authored complete expectations before projection.
    for case in &cases {
        let key = serde_json::to_string(&case["selection"])?;
        if let std::collections::btree_map::Entry::Vacant(entry) = natives.entry(key.clone()) {
            let selection: Selection = serde_json::from_value(case["selection"].clone())?;
            entry.insert(ValidationPlan::compile(&catalogue, &selection)?);
        }
        let native = natives.get(&key).ok_or("native plan missing")?;
        let expected = serde_json::to_vec(&case["expected"])?;
        let checked = native.validate(&RawDocument::parse(&expected)?);
        assert!(checked.structure_valid(), "{}: {checked:?}", case["id"]);
    }
    assert_eq!(natives.len(), 7);
    let mut checked = 0;
    for plan in &plans {
        let selected = cases
            .iter()
            .filter(|c| c["id"] == plan.identity().id)
            .collect::<Vec<_>>();
        assert_eq!(selected.len(), 16);
        for case in selected {
            let source = serde_json::to_vec(&case["source"])?;
            let context = serde_json::to_vec(&case["context"])?;
            let result = plan.project(&source, &context)?;
            assert_eq!(result.original, source);
            assert_eq!(result.context, context);
            assert_eq!(result.report.source_sha256, hash(&source));
            assert_eq!(result.report.context_sha256, hash(&context));
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| format!("{}: {:?}", case["id"], result.report.refusal))?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, case["expected"]);
            assert_eq!(
                result.report.candidate_sha256.as_deref(),
                Some(hash(candidate.as_bytes()).as_str())
            );
            assert!(
                result
                    .report
                    .target_validation
                    .as_ref()
                    .is_some_and(|v| v.structure_valid())
            );
            assert_eq!(result.report.rules.len(), 1);
            let rule = &result.report.rules[0];
            assert_eq!(rule.rule.source_field(), "command_uid");
            assert_eq!(
                rule.rule.target_path(),
                "event.ecspect.remediation_command.uid"
            );
            assert!(matches!(rule.effect, Effect::Copy));
            assert!(result.report.source_advisories.is_empty());
            assert!(!result.report.complete_source_conversion);
            assert!(
                result
                    .report
                    .unconverted_source_attributes
                    .iter()
                    .any(|p| p == "message")
            );
            let retried = plan.project(&source, candidate.as_bytes())?;
            assert_eq!(retried.candidate.as_deref(), Some(candidate));
            assert!(matches!(
                retried.report.rules[0].effect,
                Effect::AlreadyPresent
            ));
            checked += 1;
        }
    }
    assert_eq!(checked, 64);
    Ok(())
}

fn refuses(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    expected: Refusal,
) -> TestResult {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let result = plan.project(&source, &context)?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        serde_json::to_value(expected)?
    );
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    assert!(result.report.candidate_sha256.is_none());
    Ok(())
}

#[test]
fn required_command_uid_refuses_missing_malformed_and_conflicting_values() -> TestResult {
    let (root, cases) = inputs()?;
    let catalogue = Catalogue::load(&root)?;
    let ids = cases
        .iter()
        .map(|c| c["id"].as_str().ok_or("ID missing"))
        .collect::<Result<BTreeSet<_>, _>>()?
        .into_iter()
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 4);
    let plans = ConversionPlan::load_many(&catalogue, &ids)?;
    let mut routes = 0;
    for plan in &plans {
        for case in cases
            .iter()
            .filter(|c| c["id"] == plan.identity().id && c["source"]["command_uid"] == "")
        {
            // A populated context never repairs required source presence.
            let mut missing = case["source"].clone();
            missing
                .as_object_mut()
                .ok_or("source object required")?
                .remove("command_uid");
            for context in [&case["context"], &case["expected"]] {
                refuses(plan, &missing, context, Refusal::SourceValue)?;
                for value in [Value::Null, json!(42), json!(true), json!([]), json!({})] {
                    let mut malformed = case["source"].clone();
                    malformed["command_uid"] = value;
                    refuses(plan, &malformed, context, Refusal::SourceValue)?;
                }
            }
            let mut conflict = case["expected"].clone();
            conflict["event"]["ecspect"]["remediation_command"]["uid"] =
                json!("independent different command");
            refuses(plan, &case["source"], &conflict, Refusal::TargetConflict)?;
            for (field, value) in [("class_uid", 6007), ("activity_id", 77)] {
                let mut header = case["source"].clone();
                header[field] = json!(value);
                refuses(plan, &header, &case["context"], Refusal::SourceHeader)?;
            }
            if (1..=6).contains(&case["activity_id"].as_u64().ok_or("activity missing")?) {
                let mut wrong = case["context"].clone();
                wrong["ecspect"]["activity"] = json!("apply");
                refuses(plan, &case["source"], &wrong, Refusal::TargetInvalid)?;
            }
            routes += 1;
        }
    }
    assert_eq!(routes, 32);
    Ok(())
}
