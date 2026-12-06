//! Release-bound API activity, process injection and databucket encryption codes.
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

fn project(plan: &ConversionPlan, source: &Value, context: &Value) -> Result<Option<Value>, Error> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let result = plan.project_with_evidence(
        &source,
        &context,
        &BTreeMap::new(),
        Some(&FreshRecordPreconditions {
            source_sha256: digest(&source),
            context_sha256: digest(&context),
        }),
    )?;
    result
        .candidate
        .map(|value| serde_json::from_str(&value))
        .transpose()
        .map_err(Into::into)
}

#[test]
fn process_injection_ptrace_has_its_own_release_bound_code() -> Result<(), Error> {
    let catalogue = Catalogue::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let context = json!({"@timestamp":"2026-11-20T12:00:00Z","ecspect":{"activity":"create","class":"process"},
        "event":{"category":["process"],"dataset":"qualification.codes","kind":"event"},"process":{"entity_id":"process-a","pid":42}});
    for release in [OcsfRelease::V1_9_0, OcsfRelease::V1_10_0] {
        let plan = ConversionPlan::load_for_release(
            &catalogue,
            "ocsf.process_activity.reported_codes",
            release,
        )?;
        for code in [0, 1, 3, 4, 5, 99] {
            let accepted = code != 5 && (code != 4 || release == OcsfRelease::V1_10_0);
            let output = project(
                &plan,
                &json!({"class_uid":1007,"activity_id":1,"injection_type_id":code}),
                &context,
            )?;
            assert_eq!(
                output.is_some(),
                accepted,
                "{} process code {code}",
                release.version()
            );
            if let Some(value) = output {
                assert_eq!(
                    value.pointer("/event/ecspect/reported/process_activity/injection_type_id"),
                    Some(&json!(code))
                );
            }
        }
    }
    Ok(())
}

#[test]
fn databucket_reports_rc4_and_keeps_the_original_producer_label() -> Result<(), Error> {
    let catalogue = Catalogue::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let context = json!({"@timestamp":"2026-11-20T12:00:00Z","cloud":{"account":{"id":"reported-account"},"provider":"reported-provider"},
        "event":{"action":"log","dataset":"qualification.codes","kind":"asset"}});
    for release in [OcsfRelease::V1_9_0, OcsfRelease::V1_10_0] {
        let plan = ConversionPlan::load_for_release(
            &catalogue,
            "ocsf.cloud_resources_inventory_info.reported_databucket",
            release,
        )?;
        for (code, label) in [
            (0, None),
            (3, Some("Reported AES spelling")),
            (7, Some("Reported RC4 spelling")),
            (7, None),
            (8, None),
            (99, Some("Vendor algorithm")),
        ] {
            let mut algorithm = json!({"algorithm_id":code});
            if let Some(label) = label {
                algorithm["algorithm"] = json!(label);
            }
            let output = project(
                &plan,
                &json!({"class_uid":5023,"activity_id":1,"databucket":{"uid":"bucket-a","type_id":0,"encryption_details":algorithm}}),
                &context,
            )?;
            let accepted =
                matches!(code, 0 | 3 | 99) || (code == 7 && release == OcsfRelease::V1_10_0);
            assert_eq!(
                output.is_some(),
                accepted,
                "{} encryption code {code}",
                release.version()
            );
            if let Some(value) = output {
                let owner = &value["entity"]["target"][0]["ecspect"]["encryption"];
                assert_eq!(owner.get("algorithm_label").and_then(Value::as_str), label);
                assert_eq!(
                    owner.get("algorithm").and_then(Value::as_str),
                    match code {
                        3 => Some("aes"),
                        7 => Some("rc4"),
                        _ => None,
                    }
                );
                assert_eq!(
                    owner.get("unmapped_algorithm_code").and_then(Value::as_i64),
                    matches!(code, 0 | 99).then_some(code)
                );
            }
        }
    }
    Ok(())
}

#[test]
fn nested_file_encryption_codes_keep_the_fingerprint_owners_distinct() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let file = "script_activity_reported_source_associations.ncl";
    let declaration = |release: OcsfRelease| {
        ecspect_core::evaluate(&root.join(release.registry_directory()).join(file), None)
    };
    let old = declaration(OcsfRelease::V1_9_0)?;
    let new = declaration(OcsfRelease::V1_10_0)?;
    let (old, new) = (
        &old["source_owned_groups"][0]["records"]["children"][0],
        &new["source_owned_groups"][0]["records"]["children"][0],
    );
    assert_eq!(new["source_object"], "file");
    let (old_encryption, new_encryption) = (&old["children"][0], &new["children"][0]);
    assert_eq!(new_encryption["source_object"], "encryption_details");
    let integer = |item: &Value| item["integers"][0].clone();
    assert_eq!(
        integer(old_encryption)["enum_codes"],
        json!([0, 1, 2, 3, 4, 5, 6, 99])
    );
    assert_eq!(
        integer(new_encryption)["enum_codes"],
        json!([0, 1, 2, 3, 4, 5, 6, 7, 99])
    );
    assert_eq!(new["children"][1]["source_object"], "fingerprint");
    assert_eq!(
        new["children"][1]["integers"],
        old["children"][1]["integers"]
    );
    Ok(())
}

#[test]
fn registered_api_list_keeps_the_producer_action() -> Result<(), Error> {
    let catalogue = Catalogue::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    for release in [OcsfRelease::V1_9_0, OcsfRelease::V1_10_0] {
        let plan =
            ConversionPlan::load_for_release(&catalogue, "ocsf.api_activity.event_time", release)?;
        for (code, activity) in [(2, "read"), (5, "list")] {
            let input = serde_json::to_vec(
                &json!({"class_uid":6003,"activity_id":code,"metadata":{"version":release.version()},"time":1795176000000_i64}),
            )?;
            let context = json!({"@timestamp":"2026-11-20T12:00:00Z","event":{"dataset":"lab.api_activity","kind":"event","category":["api"],"action":"provider.enumerate_v2"},"source":{"ip":"192.0.2.10"},"ecspect":{"class":"api_activity","activity":activity}});
            let ctx = serde_json::to_vec(&context)?;
            let result = plan.project(&input, &ctx)?;
            assert_eq!(result.original, input);
            assert_eq!(result.context, ctx);
            if code == 5 && release == OcsfRelease::V1_9_0 {
                assert!(result.candidate.is_none());
            } else {
                let body = result.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!(
                        "{release:?} {code} refused: {:?}",
                        result.report.refusal
                    ))
                })?;
                let output: Value = serde_json::from_str(body)?;
                assert_eq!(output["ecspect"]["activity"], activity);
                assert_eq!(output["event"]["action"], "provider.enumerate_v2");
                assert_eq!(output["source"]["ip"], "192.0.2.10");
                let mut missing = context.clone();
                missing["event"]
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("event fixture is missing".into()))?
                    .remove("action");
                let missing = serde_json::to_vec(&missing)?;
                assert!(plan.project(&input, &missing)?.candidate.is_none());
            }
        }
    }
    Ok(())
}
