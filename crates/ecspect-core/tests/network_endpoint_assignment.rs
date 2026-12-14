//! A producer's assignment certainty is not an inferred endpoint or direction.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::OnceLock};

const TARGET: &str = "/event/ecspect/network/source_destination_assignment_known";
const ROUTES: [(u64, &str); 9] = [
    (0, ""),
    (1, "connection_open"),
    (2, "connection_close"),
    (3, "connection_reset"),
    (4, "connection_fail"),
    (5, "connection_refuse"),
    (6, "traffic"),
    (7, "listen"),
    (99, ""),
];

fn plan() -> Result<&'static ConversionPlan, Error> {
    static PLAN: OnceLock<Result<ConversionPlan, String>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let root = std::env::var_os("ECSPECT_ASSIGNMENT_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
        Catalogue::load(&root)
            .and_then(|catalogue| {
                ConversionPlan::load(&catalogue, "ocsf.network_activity.endpoint_assignment")
            })
            .map_err(|error| error.to_string())
    })
    .as_ref()
    .map_err(|error| Error::Invalid(error.clone()))
}

fn context(activity: u64, action: &str) -> Value {
    let mut value = json!({
        "@timestamp":"2026-11-25T12:00:00Z",
        "event":{"kind":"event","dataset":"qualification.endpoint_assignment",
                 "sequence":9007199254740993_u64},
        "source":{"ip":"192.0.2.20","port":45678},
        "destination":{"ip":"198.51.100.9","port":443}
    });
    if matches!(activity, 0 | 99) {
        value["ecspect"] = json!({"normalization":{"unmapped":[{
            "source_field":"activity_id",
            "reason":if activity == 0 {"unknown_value"} else {"unsupported"}
        }]}});
    } else {
        value["ecspect"] = json!({"class":"network","activity":action});
        value["event"]["category"] = json!(["network"]);
        value["network"] = json!({"protocol":"independently-observed-protocol"});
    }
    value
}

fn source(activity: u64, flag: Option<Value>) -> Value {
    let mut value = json!({"class_uid":4001,"activity_id":activity,
        "src_endpoint":{"ip":"192.0.2.20","port":45678},
        "dst_endpoint":{"ip":"198.51.100.9","port":443}});
    if let Some(flag) = flag {
        value["is_src_dst_assignment_known"] = flag;
    }
    value
}

fn refuse(source: &Value, context: &Value, reason: &str) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    let independent = serde_json::to_vec(context)?;
    let result = plan()?.project(&raw, &independent)?;
    assert!(
        result.candidate.is_none(),
        "unexpected candidate: {:?}",
        result.candidate
    );
    assert_eq!(serde_json::to_value(result.report.refusal)?, json!(reason));
    assert_eq!(result.original, raw);
    assert_eq!(result.context, independent);
    Ok(())
}

#[test]
fn all_nine_routes_preserve_true_false_absence_and_originals() -> Result<(), Error> {
    let plan = plan()?;
    let mut activities: Vec<_> = plan
        .routes()
        .iter()
        .flat_map(|route| route.source_activities.iter().copied())
        .collect();
    activities.sort_unstable();
    assert_eq!(activities, vec![0, 1, 2, 3, 4, 5, 6, 7, 99]);
    for (activity, action) in ROUTES {
        let original_context = context(activity, action);
        let independent = serde_json::to_vec(&original_context)?;
        for flag in [None, Some(false), Some(true)] {
            let input = source(activity, flag.map(|value| json!(value)));
            let raw = serde_json::to_vec(&input)?;
            let result = plan.project(&raw, &independent)?;
            let candidate = result.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!("activity {activity}: {:?}", result.report))
            })?;
            let mut expected = original_context.clone();
            if let Some(flag) = flag {
                expected["event"]["ecspect"]["network"] =
                    json!({"source_destination_assignment_known":flag});
            }
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, raw);
            assert_eq!(result.context, independent);
            assert!(!result.report.complete_source_conversion);
            assert!(
                result
                    .report
                    .unconverted_source_attributes
                    .iter()
                    .any(|name| name == "src_endpoint")
            );
            assert_eq!(
                serde_json::to_value(result.report.rules[0].effect)?,
                json!(if flag.is_some() { "copy" } else { "absent" })
            );
            let replay = plan.project(&raw, candidate.as_bytes())?;
            assert_eq!(replay.candidate.as_deref(), Some(candidate));
            assert_eq!(
                serde_json::to_value(replay.report.rules[0].effect)?,
                json!(if flag.is_some() {
                    "already_present"
                } else {
                    "absent"
                })
            );
        }
    }
    Ok(())
}

#[test]
fn boolean_types_conflicts_and_source_absence_refuse_atomically() -> Result<(), Error> {
    for (activity, action) in ROUTES {
        let context = context(activity, action);
        for wrong in [
            json!(null),
            json!(0),
            json!(1),
            json!("false"),
            json!([]),
            json!({}),
        ] {
            refuse(&source(activity, Some(wrong)), &context, "source_value")?;
        }
        for flag in [false, true] {
            let mut conflict = context.clone();
            conflict["event"]["ecspect"]["network"] =
                json!({"source_destination_assignment_known":!flag});
            assert!(conflict.pointer(TARGET).is_some());
            refuse(
                &source(activity, Some(json!(flag))),
                &conflict,
                "target_conflict",
            )?;
            refuse(&source(activity, None), &conflict, "target_without_source")?;
        }
    }
    Ok(())
}

#[test]
fn assignment_does_not_supply_classification_or_bypass_ecs() -> Result<(), Error> {
    let input = source(1, Some(json!(true)));
    let context = context(1, "connection_open");
    let mut bad_uid = input.clone();
    bad_uid["class_uid"] = json!(4003);
    refuse(&bad_uid, &context, "source_header")?;
    let mut bad_activity = input.clone();
    bad_activity["activity_id"] = json!(88);
    refuse(&bad_activity, &context, "source_header")?;
    for protocol in [json!(null), json!(""), json!("   ")] {
        let mut missing = context.clone();
        missing["network"]["protocol"] = protocol;
        refuse(&input, &missing, "context_requirement")?;
    }
    let mut bad_ecs = context.clone();
    bad_ecs["network"]["bytes"] = json!(1.5);
    refuse(&input, &bad_ecs, "target_invalid")?;
    let mut wrong_class = context.clone();
    wrong_class["ecspect"]["class"] = json!("dns");
    refuse(&input, &wrong_class, "target_invalid")?;
    let mut flat = context.clone();
    flat.as_object_mut()
        .ok_or_else(|| Error::Invalid("context object required".into()))?
        .insert("process.parent.pid".into(), json!(42));
    refuse(&input, &flat, "target_invalid")?;
    Ok(())
}

#[path = "network_endpoint_assignment/initiator.rs"]
mod initiator;

#[path = "network_endpoint_assignment/identity.rs"]
mod identity;
