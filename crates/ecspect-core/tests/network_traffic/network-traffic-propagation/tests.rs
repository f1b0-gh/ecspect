//! Preserve the established class routes while applying the independent traffic oracle.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf, sync::OnceLock};
fn cases() -> Result<Vec<Value>, Error> {
    Ok(serde_json::from_str(include_str!("cases.json"))?)
}
fn plans() -> Result<&'static BTreeMap<String, ConversionPlan>, Error> {
    static PLANS: OnceLock<Result<BTreeMap<String, ConversionPlan>, String>> = OnceLock::new();
    PLANS
        .get_or_init(|| {
            let load = || -> Result<_, Error> {
                let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
                let catalogue = Catalogue::load(&root)?;
                let mut plans = BTreeMap::new();
                for case in cases()? {
                    let class = case["source_class"]
                        .as_str()
                        .ok_or_else(|| Error::Invalid("class".into()))?;
                    if !plans.contains_key(class) {
                        eprintln!("preparing traffic conversion: {class}");
                        plans.insert(
                            class.to_owned(),
                            ConversionPlan::load(&catalogue, &format!("ocsf.{class}.traffic"))?,
                        );
                        eprintln!("prepared traffic conversion: {class}");
                    }
                }
                assert_eq!(plans.len(), 9);
                Ok(plans)
            };
            load().map_err(|error| error.to_string())
        })
        .as_ref()
        .map_err(|error| Error::Invalid(error.clone()))
}
fn plan(case: &Value) -> Result<&'static ConversionPlan, Error> {
    let name = case["source_class"]
        .as_str()
        .ok_or_else(|| Error::Invalid("class".into()))?;
    plans()?
        .get(name)
        .ok_or_else(|| Error::Invalid("missing class plan".into()))
}
#[test]
fn nine_classes_preserve_120_guarded_contexts_and_replay_exact_results() -> Result<(), Error> {
    let all = cases()?;
    assert_eq!(all.len(), 120);
    for case in all {
        let plan = plan(&case)?;
        assert_eq!(
            plan.source_descriptions()
                .keys()
                .filter(|p| *p == "traffic" || p.starts_with("traffic."))
                .count(),
            30
        );
        let raw = serde_json::to_vec(&case["source"])?;
        let context = serde_json::to_vec(&case["context"])?;
        let result = plan.project(&raw, &context)?;
        let candidate = result.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!(
                "{} route {}: {:?}",
                case["source_class"], case["route_index"], result.report
            ))
        })?;
        assert_eq!(
            serde_json::from_str::<Value>(candidate)?,
            case["expected"],
            "{} route {}",
            case["source_class"],
            case["route_index"]
        );
        assert_eq!(result.original, raw);
        assert_eq!(result.context, context);
        assert_eq!(
            plan.project(&raw, candidate.as_bytes())?
                .candidate
                .as_deref(),
            Some(candidate)
        );
    }
    Ok(())
}
#[test]
fn wrong_peers_arrays_and_counter_conflicts_refuse_every_context_atomically() -> Result<(), Error> {
    for case in cases()? {
        for change in 0..5 {
            let mut raw = case["source"].clone();
            let mut context = case["context"].clone();
            match change {
                0 => raw["src_endpoint"]["ip"] = json!("203.0.113.99"),
                1 => raw["dst_endpoint"]["ip"] = json!("203.0.113.99"),
                2 => context["source"] = json!([{"ip":"192.0.2.10"}]),
                3 => raw["traffic"] = Value::Null,
                _ => context["destination"]["bytes"] = json!(7),
            }
            let raw = serde_json::to_vec(&raw)?;
            let context = serde_json::to_vec(&context)?;
            let result = plan(&case)?.project(&raw, &context)?;
            assert!(
                result.candidate.is_none(),
                "{} route {} change {change}",
                case["source_class"],
                case["route_index"]
            );
            assert_eq!(result.original, raw);
            assert_eq!(result.context, context);
        }
    }
    Ok(())
}
#[test]
fn absence_does_not_fabricate_observations_or_require_missing_peers() -> Result<(), Error> {
    for case in cases()? {
        let raw = serde_json::to_vec(
            &json!({"class_uid":case["source"]["class_uid"],"activity_id":case["activity"]}),
        )?;
        let context = serde_json::to_vec(&case["context"])?;
        let result = plan(&case)?.project(&raw, &context)?;
        let candidate = result.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!("absent traffic refused: {:?}", result.report))
        })?;
        assert_eq!(serde_json::from_str::<Value>(candidate)?, case["context"]);
    }
    Ok(())
}

#[test]
fn file_routes_require_independent_file_context_even_without_traffic() -> Result<(), Error> {
    let mut refusals = 0;
    for case in cases()? {
        if case["context"]["ecspect"]["class"] != "file" {
            continue;
        }
        for missing in ["file", "name"] {
            let mut context = case["context"].clone();
            let parent = if missing == "file" {
                &mut context
            } else {
                &mut context["file"]
            };
            parent
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("file context object".into()))?
                .remove(missing);
            let context = serde_json::to_vec(&context)?;
            for source in [
                case["source"].clone(),
                json!({"class_uid":case["source"]["class_uid"],"activity_id":case["activity"]}),
            ] {
                let raw = serde_json::to_vec(&source)?;
                let result = plan(&case)?.project(&raw, &context)?;
                assert!(
                    result.candidate.is_none(),
                    "missing {missing} was fabricated"
                );
                assert_eq!(result.original, raw);
                assert_eq!(result.context, context);
                refusals += 1;
            }
        }
    }
    assert_eq!(refusals, 24);
    Ok(())
}

#[test]
fn shared_nickel_rule_keeps_the_first_nine_routes_unchanged() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.network_activity.traffic")?;
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../network-traffic-native-routes/fixture/cases.json"
    ))?;
    assert_eq!(cases.len(), 9);
    for case in cases {
        let raw = serde_json::to_vec(&case["source"])?;
        let context = serde_json::to_vec(&case["context"])?;
        let result = plan.project(&raw, &context)?;
        let candidate = result.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!("first class regression: {:?}", result.report))
        })?;
        assert_eq!(serde_json::from_str::<Value>(candidate)?, case["expected"]);
        assert_eq!(
            plan.project(&raw, candidate.as_bytes())?
                .candidate
                .as_deref(),
            Some(candidate)
        );
    }
    Ok(())
}
