//! Independent source/candidate examples exercised through ConversionPlan.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs, path::PathBuf, sync::OnceLock};

fn root() -> PathBuf {
    env::var_os("ECSPECT_SSO_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}
fn plan() -> Result<&'static ConversionPlan, Error> {
    static PLAN: OnceLock<Result<ConversionPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| {
        ConversionPlan::load(
            &Catalogue::load(&root())?,
            "ocsf.cloud_resources_inventory_info.sso_endpoints",
        )
    })
    .as_ref()
    .map_err(|e| Error::Invalid(e.to_string()))
}
fn fixture() -> Result<(Value, Value), Error> {
    let raw = json!({"class_uid":5023,"activity_id":1,"idp":{"uid":"provider-1","name":"Provider",
        "sso":{"login_endpoint":"https://example.test/login","logout_endpoint":"https://example.test/logout",
               "metadata_endpoint":"https://example.test/metadata"}}});
    let mut context: Value = serde_json::from_slice(&fs::read(
        root().join("fixtures/original-size-states/cloud_resource_inventory.json"),
    )?)?;
    context["service"] = json!({"target":{"id":"provider-1","name":"Provider"}});
    context["ecspect"] = json!({"target":{"idp_source":{"binding":"target_service","service_ref":"/service/target",
        "uid_ref":"/service/target/id","name_ref":"/service/target/name","sso_ref":"/event/ecspect/identity_configuration/1"}}});
    context["event"]["ecspect"] = json!({"identity_configuration":[
        {"context":"sso","login_endpoint_ref":"/url/1/full"},
        {"context":"sso","login_endpoint_ref":"/url/3/full","logout_endpoint_ref":"/url/0/full","metadata_endpoint_ref":"/url/2/full"}]});
    context["url"] = json!([{}, {"full":"https://foreign.test/keep"}, {}, {}]);
    Ok((raw, context))
}
fn associations(
    raw: &[u8],
    context: &[u8],
    present: bool,
) -> BTreeMap<String, AssociationDeclaration> {
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    ["login", "logout", "metadata"]
        .into_iter()
        .map(|role| {
            (
                role.into(),
                AssociationDeclaration {
                    source_sha256: hash(raw),
                    context_sha256: hash(context),
                    pairs: if present {
                        vec![OccurrencePair {
                            source: "/idp/sso".into(),
                            target: "/ecspect/target/idp_source".into(),
                        }]
                    } else {
                        vec![]
                    },
                },
            )
        })
        .collect()
}
fn project(raw: &Value, context: &Value) -> Result<Option<String>, Error> {
    let source = serde_json::to_vec(raw)?;
    let target = serde_json::to_vec(context)?;
    let run = plan()?.project_with_associations(
        &source,
        &target,
        &associations(&source, &target, raw.pointer("/idp/sso").is_some()),
    )?;
    assert_eq!(run.original, source);
    assert_eq!(run.context, target);
    assert!(!run.report.complete_source_conversion);
    Ok(run.candidate)
}
fn remove(v: &mut Value, path: &str, key: &str) -> Result<(), Error> {
    v.pointer_mut(path)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::Invalid("fixture owner missing".into()))?
        .remove(key);
    Ok(())
}

#[test]
fn projects_three_roles_for_all_activities_and_both_identity_alternatives() -> Result<(), Error> {
    for activity in [0, 1, 2, 99] {
        for identity in ["uid", "name", "both"] {
            let (mut raw, mut context) = fixture()?;
            raw["activity_id"] = json!(activity);
            if activity == 99 {
                raw["activity_name"] = json!("Discovered");
            }
            context["event"]["action"] = json!(match activity {
                2 => "collect",
                0 => "unknown",
                99 => "Discovered",
                _ => "log",
            });
            if matches!(activity, 0 | 99) {
                context["event"]["kind"] = json!("event");
                context["ecspect"]["normalization"]["unmapped"] = json!([{
                    "source_field": "activity_id",
                    "reason": if activity == 0 { "unknown_value" } else { "unsupported" }
                }]);
            }
            if identity == "uid" {
                remove(&mut raw, "/idp", "name")?;
                remove(&mut context, "/ecspect/target/idp_source", "name_ref")?;
                remove(&mut context, "/service/target", "name")?;
            }
            if identity == "name" {
                remove(&mut raw, "/idp", "uid")?;
                remove(&mut context, "/ecspect/target/idp_source", "uid_ref")?;
                remove(&mut context, "/service/target", "id")?;
            }
            let candidate = project(&raw, &context)?.ok_or_else(|| {
                Error::Invalid(format!("SSO projection refused {activity}/{identity}"))
            })?;
            let mut expected = context;
            expected["url"][3]["full"] = json!("https://example.test/login");
            expected["url"][0]["full"] = json!("https://example.test/logout");
            expected["url"][2]["full"] = json!("https://example.test/metadata");
            assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
            assert_eq!(
                project(&raw, &expected)?.as_deref(),
                Some(candidate.as_str())
            );
        }
    }
    Ok(())
}
#[test]
fn refuses_foreign_or_partial_identity_evidence() -> Result<(), Error> {
    for mutation in 0..7 {
        let (mut raw, mut context) = fixture()?;
        match mutation {
            0 => context["service"]["target"]["id"] = json!("foreign"),
            1 => context["service"]["target"]["name"] = json!("foreign"),
            2 => raw["idp"]["name"] = Value::Null,
            3 => raw["idp"]["uid"] = json!(42),
            4 => {
                remove(&mut raw, "/idp", "name")?;
                remove(&mut raw, "/idp", "uid")?;
            }
            5 => {
                remove(&mut context, "/ecspect/target/idp_source", "uid_ref")?;
            }
            _ => context["ecspect"]["target"]["idp_source"]["binding"] = json!("origin_service"),
        }
        assert!(
            project(&raw, &context)?.is_none(),
            "identity mutation {mutation}"
        );
    }
    Ok(())
}
#[test]
fn refuses_bad_roles_and_noncanonical_references() -> Result<(), Error> {
    for mutation in 0..5 {
        let (raw, mut context) = fixture()?;
        match mutation {
            0 => {
                context["event"]["ecspect"]["identity_configuration"][1]["context"] = json!("scim")
            }
            1 => {
                context["ecspect"]["target"]["idp_source"]["sso_ref"] =
                    json!("/event/ecspect/identity_configuration/01")
            }
            2 => {
                context["event"]["ecspect"]["identity_configuration"][1]["login_endpoint_ref"] =
                    json!("/url/3/original")
            }
            3 => {
                context["event"]["ecspect"]["identity_configuration"][1]["logout_endpoint_ref"] =
                    Value::Null
            }
            _ => {
                context["event"]["ecspect"]["identity_configuration"][1]["metadata_endpoint_ref"] =
                    json!("/url/999/full")
            }
        }
        assert!(
            project(&raw, &context)?.is_none(),
            "reference mutation {mutation}"
        );
    }
    Ok(())
}
#[test]
fn conflict_or_final_validation_failure_publishes_no_partial_result() -> Result<(), Error> {
    let (raw, mut context) = fixture()?;
    context["url"][2]["full"] = json!("https://conflict.test/metadata");
    assert!(project(&raw, &context)?.is_none());
    let (raw, mut context) = fixture()?;
    context["@timestamp"] = json!("not-a-date");
    assert!(project(&raw, &context)?.is_none());
    Ok(())
}
#[test]
fn optional_absence_remains_distinct_from_null_and_target_without_source() -> Result<(), Error> {
    let (mut raw, mut context) = fixture()?;
    remove(&mut raw, "/idp/sso", "metadata_endpoint")?;
    remove(
        &mut context,
        "/event/ecspect/identity_configuration/1",
        "metadata_endpoint_ref",
    )?;
    assert!(project(&raw, &context)?.is_some());
    raw["idp"]["sso"]["metadata_endpoint"] = Value::Null;
    assert!(project(&raw, &context)?.is_none());
    let (mut raw, mut context) = fixture()?;
    remove(&mut raw, "/idp/sso", "metadata_endpoint")?;
    context["url"][2]["full"] = json!("https://example.test/metadata");
    assert!(project(&raw, &context)?.is_none());
    let (mut raw, mut context) = fixture()?;
    remove(&mut raw, "/idp", "sso")?;
    remove(&mut context, "/ecspect/target/idp_source", "sso_ref")?;
    remove(&mut context, "/event", "ecspect")?;
    assert!(project(&raw, &context)?.is_some());
    Ok(())
}
#[test]
fn duplicate_runtime_destination_is_refused_atomically() -> Result<(), Error> {
    let (raw, mut context) = fixture()?;
    context["event"]["ecspect"]["identity_configuration"][1]["logout_endpoint_ref"] =
        json!("/url/3/full");
    assert!(project(&raw, &context)?.is_none());
    Ok(())
}
#[test]
fn association_digests_and_anchor_are_required() -> Result<(), Error> {
    let (raw, context) = fixture()?;
    let raw = serde_json::to_vec(&raw)?;
    let context = serde_json::to_vec(&context)?;
    for mutation in 0..3 {
        let mut declarations = associations(&raw, &context, true);
        let d = declarations
            .get_mut("login")
            .ok_or_else(|| Error::Invalid("fixture association".into()))?;
        match mutation {
            0 => d.source_sha256 = "0".repeat(64),
            1 => d.pairs[0].target = "/url/3".into(),
            _ => d.pairs.clear(),
        }
        assert!(
            plan()?
                .project_with_associations(&raw, &context, &declarations)?
                .candidate
                .is_none()
        );
    }
    Ok(())
}
#[test]
fn preserves_exact_unrelated_numbers() -> Result<(), Error> {
    let (raw, context) = fixture()?;
    let raw = serde_json::to_vec(&raw)?;
    let text = serde_json::to_string(&context)?;
    let context = format!(
        "{},\"exact\":18446744073709551617}}",
        text.strip_suffix('}')
            .ok_or_else(|| Error::Invalid("object fixture".into()))?
    );
    let result = plan()?.project_with_associations(
        &raw,
        context.as_bytes(),
        &associations(&raw, context.as_bytes(), true),
    )?;
    let candidate = result
        .candidate
        .ok_or_else(|| Error::Invalid("exact projection refused".into()))?;
    assert!(candidate.contains("18446744073709551617"));
    Ok(())
}

// Removing final record validation would wrongly publish this partial record.
#[test]
fn unknown_activity_requires_explicit_normalization_gap() -> Result<(), Error> {
    let (mut raw, mut context) = fixture()?;
    raw["activity_id"] = json!(0);
    context["event"]["kind"] = json!("event");
    context["event"]["action"] = json!("unknown");
    let source = serde_json::to_vec(&raw)?;
    let target = serde_json::to_vec(&context)?;
    let run = plan()?.project_with_associations(
        &source,
        &target,
        &associations(&source, &target, true),
    )?;
    assert!(run.candidate.is_none());
    assert_eq!(run.original, source);
    assert_eq!(run.context, target);
    let report = serde_json::to_value(run.report)?;
    let diagnostics = report
        .pointer("/target_validation/diagnostics")
        .and_then(Value::as_array)
        .ok_or_else(|| Error::Invalid("final validation diagnostics required".into()))?;
    assert!(diagnostics.iter().any(|entry| {
        entry.pointer("/diagnostic/code") == Some(&json!("required"))
            && entry.pointer("/diagnostic/path") == Some(&json!("/ecspect/normalization/unmapped"))
    }));
    context["ecspect"]["normalization"]["unmapped"] = json!([{
        "source_field":"activity_id", "reason":"unknown_value"
    }]);
    assert!(project(&raw, &context)?.is_some());
    Ok(())
}

// Refusing equal shared destinations loses a valid native SSO representation.
#[test]
fn shared_url_preserves_all_roles_and_replays_without_duplicate_fields() -> Result<(), Error> {
    for share_metadata in [false, true] {
        for preexisting in [false, true] {
            let (mut raw, mut context) = fixture()?;
            raw["idp"]["sso"]["logout_endpoint"] = json!("https://example.test/login");
            context["event"]["ecspect"]["identity_configuration"][1]["logout_endpoint_ref"] =
                json!("/url/3/full");
            if share_metadata {
                raw["idp"]["sso"]["metadata_endpoint"] = json!("https://example.test/login");
                context["event"]["ecspect"]["identity_configuration"][1]["metadata_endpoint_ref"] =
                    json!("/url/3/full");
            }
            if preexisting {
                context["url"][3]["full"] = json!("https://example.test/login");
            }
            let source = serde_json::to_vec(&raw)?;
            let target = serde_json::to_vec(&context)?;
            let run = plan()?.project_with_associations(
                &source,
                &target,
                &associations(&source, &target, true),
            )?;
            let candidate = run.candidate.ok_or_else(|| {
                Error::Invalid(format!(
                    "shared URL refused: metadata={share_metadata}, preexisting={preexisting}"
                ))
            })?;
            let mut expected = context;
            expected["url"][3]["full"] = json!("https://example.test/login");
            if !share_metadata {
                expected["url"][2]["full"] = json!("https://example.test/metadata");
            }
            assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
            assert_eq!(
                project(&raw, &expected)?.as_deref(),
                Some(candidate.as_str())
            );
            let report = serde_json::to_value(run.report)?;
            let occurrences = report["object_occurrences"]
                .as_array()
                .ok_or_else(|| Error::Invalid("role occurrence reports required".into()))?;
            assert_eq!(occurrences.len(), 3);
            for (index, role) in ["login", "logout", "metadata"].into_iter().enumerate() {
                assert_eq!(
                    occurrences[index]["source_pointer"],
                    format!("/idp/sso/{role}_endpoint")
                );
                assert_eq!(
                    occurrences[index]["target_pointer"],
                    if index < 2 || share_metadata {
                        "/url/3/full"
                    } else {
                        "/url/2/full"
                    }
                );
            }
        }
    }
    Ok(())
}
