#![forbid(unsafe_code)]

use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
    evaluate,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};

const RULE: &str = "ocsf.osint_inventory_info.indicator_times";

fn project(plan: &ConversionPlan, source: &Value, context: &Value) -> Result<Option<Value>, Error> {
    let raw = serde_json::to_vec(source)?;
    let base = serde_json::to_vec(context)?;
    let digest = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    let associations = [
        ("created_time", "/ecspect/indicator"),
        ("expiration_time", "/ecspect/indicator"),
        ("modified_time", ""),
        ("uploaded_time", "/ecspect/indicator"),
    ]
    .into_iter()
    .map(|(id, suffix)| {
        (
            id.to_owned(),
            AssociationDeclaration {
                source_sha256: digest(&raw),
                context_sha256: digest(&base),
                pairs: [
                    ("/osint/0", "/threat/indicator/1"),
                    ("/osint/1", "/threat/indicator/0"),
                ]
                .into_iter()
                .map(|(source, target)| OccurrencePair {
                    source: source.into(),
                    target: format!("{target}{suffix}"),
                })
                .collect(),
            },
        )
    })
    .collect::<BTreeMap<_, _>>();
    let projection = plan.project_with_associations(&raw, &base, &associations)?;
    assert_eq!(projection.original, raw);
    assert_eq!(projection.context, base);
    assert!(!projection.report.complete_source_conversion);
    assert_eq!(
        projection.candidate.is_none(),
        projection.report.refusal.is_some()
    );
    projection
        .candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Into::into)
}

#[test]
fn osint_indicator_times_preserve_distinct_instants_and_owners() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, RULE)?;
    for (activity_id, action) in [
        (1, Some("log")),
        (2, Some("collect")),
        (0, None),
        (99, None),
    ] {
        let source = json!({
            "class_uid": 5021,
            "activity_id": activity_id,
            "osint": [
                {"type_id": 2, "value": "first.example", "created_time": -1,
                 "expiration_time_dt": "1970-01-01T01:00:04.008+01:00",
                 "modified_time": 2005, "modified_time_dt": "1970-01-01T00:00:02.005Z",
                 "uploaded_time": 3007},
                {"type_id": 2, "value": "second.example", "modified_time_dt": "1970-01-01T00:00:05.009Z"}
            ]
        });
        let mut context = json!({
            "@timestamp": "2026-11-20T12:00:00Z",
            "event": {"action": action, "dataset": "qualification.osint_times", "kind": "enrichment"},
            "threat": {"indicator": [
                {"name": "second.example", "type": "domain-name", "ecspect": {"indicator": {}}},
                {"name": "first.example", "type": "domain-name", "ecspect": {"indicator": {}}}
            ]}
        });
        if action.is_none() {
            context["event"] = json!({"dataset": "qualification.osint_times", "kind": "event"});
            let reason = if activity_id == 0 {
                "unknown_value"
            } else {
                "unsupported"
            };
            context["ecspect"] = json!({"normalization":{"unmapped":[
                {"reason":reason, "source_field":"activity_id"}
            ]}});
        }
        let mut expected = context.clone();
        expected["threat"]["indicator"][0]["modified_at"] = json!("1970-01-01T00:00:05.009Z");
        expected["threat"]["indicator"][1]["modified_at"] = json!("1970-01-01T00:00:02.005Z");
        expected["threat"]["indicator"][1]["ecspect"]["indicator"] = json!({
            "created_at": "1969-12-31T23:59:59.999Z",
            "expires_at": "1970-01-01T00:00:04.008Z",
            "uploaded_at": "1970-01-01T00:00:03.007Z",
        });
        assert_eq!(project(&plan, &source, &context)?, Some(expected.clone()));
        assert_eq!(project(&plan, &source, &expected)?, Some(expected));

        for invalid_type in [json!(999_999), json!("2"), Value::Null] {
            let mut bad_indicator_type = source.clone();
            bad_indicator_type["osint"][0]["type_id"] = invalid_type;
            assert_eq!(project(&plan, &bad_indicator_type, &context)?, None);
        }
        let mut missing_indicator_type = source.clone();
        missing_indicator_type["osint"][0]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("Expected first indicator object".into()))?
            .remove("type_id");
        assert_eq!(project(&plan, &missing_indicator_type, &context)?, None);

        let mut disagree = source.clone();
        disagree["osint"][0]["modified_time_dt"] = json!("1970-01-01T00:00:02.006Z");
        assert_eq!(project(&plan, &disagree, &context)?, None);
        let mut wrong_owner = source.clone();
        wrong_owner["osint"][0]["value"] = json!("unrelated.example");
        assert_eq!(project(&plan, &wrong_owner, &context)?, None);
        let mut occupied = context;
        occupied["threat"]["indicator"][1]["ecspect"]["indicator"]["uploaded_at"] =
            json!("1970-01-01T00:00:03.008Z");
        assert_eq!(project(&plan, &source, &occupied)?, None);
    }
    Ok(())
}

#[test]
fn osint_timestamp_refuses_an_ecs_field_on_an_unrelated_owner() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let mut declaration = evaluate(
        &root.join("correspondences/native/osint_indicator_times.ncl"),
        None,
    )?;
    let rules = declaration["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("Missing paired timestamp rules".into()))?;
    let modified = rules
        .iter_mut()
        .find(|rule| rule["target_path"] == "threat.indicator.modified_at")
        .ok_or_else(|| Error::Invalid("Missing ECS indicator timestamp".into()))?;
    modified["target_object"] = json!("objects/native/origin_service");
    let literal = serde_json::to_string(&serde_json::to_string(&declaration)?)?;
    let nickel = format!("std.deserialize 'Json {literal}");
    match ConversionPlan::compile(&catalogue, nickel.as_bytes()) {
        Err(Error::Invalid(message))
            if message == "target owner lacks a current field of the required type" =>
        {
            Ok(())
        }
        Err(error) => Err(error),
        Ok(_) => Err(Error::Invalid(
            "Unrelated service acquired indicator date authority".into(),
        )),
    }
}
