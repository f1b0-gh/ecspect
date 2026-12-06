//! The 1.10 Process projection attaches privileged mode to the exact native container.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions, OcsfRelease},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path};

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn owner_flag<'a>(document: &'a Value, owner: &str) -> Option<&'a Value> {
    let observation = document
        .pointer(&format!("{owner}/ecspect/details/container_ref"))?
        .as_str()?;
    let container = document.pointer(observation)?.get("native_ref")?.as_str()?;
    document
        .pointer(container)?
        .pointer("/security_context/privileged")
}

#[test]
fn priv_mode_keeps_independent_process_and_parent_occurrences() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/whois/class-contexts.json"
    ))?;
    let cases = fixture["groups"]
        .as_array()
        .and_then(|groups| {
            groups
                .iter()
                .find(|group| group["source"]["class"] == "process_activity")
        })
        .and_then(|group| group["cases"].as_array())
        .ok_or_else(|| Error::Invalid("Missing Process activity contexts".into()))?;
    let meaning = ecspect_core::evaluate(
        &root.join("reference/ocsf/1.10.0.ncl"),
        Some("objects.container.attributes.is_privileged.description"),
    )?;
    let meaning = meaning
        .as_str()
        .ok_or_else(|| Error::Invalid("Missing OCSF container privilege description".into()))?;
    for (release, enabled) in [(OcsfRelease::V1_10_0, true), (OcsfRelease::V1_9_0, false)] {
        let plan = ConversionPlan::load_for_release(
            &catalogue,
            "ocsf.process_activity.reported_process_identity",
            release,
        )?;
        for field in [
            "process.parent_process.container.is_privileged",
            "process.container.is_privileged",
        ] {
            assert_eq!(
                plan.source_descriptions().get(field).map(String::as_str),
                enabled.then_some(meaning),
                "{field}"
            );
        }
        for activity in [1, 99] {
            let case = cases
                .iter()
                .find(|case| case["activity"] == activity)
                .ok_or_else(|| Error::Invalid("Missing Process activity context".into()))?;
            let mut context = case["context"].clone();
            context
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("Invalid Process context".into()))?
                .remove("process");
            let context = serde_json::to_vec(&context)?;
            for flag in [
                Some(json!(true)),
                Some(json!(false)),
                None,
                Some(json!("true")),
                Some(Value::Null),
            ] {
                let mut container = json!({"uid":"same-producer-id"});
                if let Some(value) = &flag {
                    container["is_privileged"] = value.clone();
                }
                let source = serde_json::to_vec(
                    &json!({"class_uid":1007,"activity_id":activity,"process":{"pid":42,"container":container,"parent_process":{"pid":7,"container":{"uid":"same-producer-id","is_privileged":false}}}}),
                )?;
                let proof = FreshRecordPreconditions {
                    source_sha256: digest(&source),
                    context_sha256: digest(&context),
                };
                let result =
                    plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&proof))?;
                assert_eq!(result.original, source);
                if enabled && flag.as_ref().is_some_and(|value| !value.is_boolean()) {
                    assert!(result.candidate.is_none() && result.report.refusal.is_some());
                    continue;
                }
                let candidate = result.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!(
                        "Process {activity} refused: {:?}",
                        result.report.refusal
                    ))
                })?;
                let doc: Value = serde_json::from_str(candidate)?;
                if enabled {
                    assert_eq!(owner_flag(&doc, "/process"), flag.as_ref());
                    assert_eq!(
                        owner_flag(&doc, "/process/parent"),
                        Some(&Value::Bool(false))
                    );
                } else {
                    assert!(owner_flag(&doc, "/process").is_none());
                    assert!(owner_flag(&doc, "/process/parent").is_none());
                    assert!(
                        result
                            .report
                            .fresh_records
                            .as_ref()
                            .ok_or_else(|| Error::Invalid("Missing fresh-record result".into()))?
                            .unconverted_source_paths
                            .iter()
                            .any(|p| p.ends_with("/is_privileged"))
                    );
                }
            }
        }
    }
    Ok(())
}
