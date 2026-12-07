//! Independent raw/context/expected examples for producer-reported SSO protocol text.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair, Rule},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs, path::PathBuf, sync::OnceLock};

fn root() -> PathBuf {
    env::var_os("ECSPECT_SSO_PROTOCOL_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}
fn plan() -> Result<&'static ConversionPlan, Error> {
    static PLAN: OnceLock<Result<ConversionPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let catalogue = Catalogue::load(&root())?;
        if let Some(path) = env::var_os("ECSPECT_SSO_PROTOCOL_BINDING") {
            ConversionPlan::compile(&catalogue, &fs::read(path)?)
        } else {
            ConversionPlan::load(&catalogue, "ocsf.cloud_resources_inventory_info.sso_text")
        }
    })
    .as_ref()
    .map_err(|error| Error::Invalid(error.to_string()))
}
fn fixture() -> Result<(Value, Value), Error> {
    let source = json!({"class_uid":5023,"activity_id":1,"idp":{
        "uid":"provider-1","name":"Provider",
        "sso":{"protocol_name":"Vendor Protocol Ω"},
        "scim":{"protocol_name":"Unrelated provisioning protocol"}}});
    let mut context: Value = serde_json::from_slice(&fs::read(
        root().join("fixtures/original-size-states/cloud_resource_inventory.json"),
    )?)?;
    context["service"] = json!({"target":{"id":"provider-1","name":"Provider"}});
    context["ecspect"] = json!({"target":{"idp_source":{
        "binding":"target_service","service_ref":"/service/target",
        "uid_ref":"/service/target/id","name_ref":"/service/target/name",
        "sso_ref":"/event/ecspect/identity_configuration/1"}}});
    context["event"]["ecspect"] = json!({"identity_configuration":[
        {"context":"sso","protocol_name":"Vendor Protocol Ω"},
        {"context":"sso"},
        {"context":"scim","protocol_name":"Unrelated provisioning protocol"}]});
    Ok((source, context))
}
fn project(source: &Value, context: &Value) -> Result<Option<String>, Error> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    // Supply independent fixed occurrence pointers under each authored rule ID;
    // expected output is never derived from the rule's target or field mapping.
    let associations: BTreeMap<_, _> = plan()?
        .rules()
        .iter()
        .filter_map(|rule| {
            let Rule::ObjectText(rule) = rule else {
                return None;
            };
            Some((
                rule.association_id.clone(),
                AssociationDeclaration {
                    source_sha256: hash(&source),
                    context_sha256: hash(&context),
                    pairs: vec![OccurrencePair {
                        source: "/idp/sso".into(),
                        target: "/ecspect/target/idp_source".into(),
                    }],
                },
            ))
        })
        .collect();
    let result = plan()?.project_with_associations(&source, &context, &associations)?;
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    assert!(!result.report.complete_source_conversion);
    assert_eq!(result.candidate.is_none(), result.report.refusal.is_some());
    assert_eq!(
        result.candidate.is_none(),
        result.report.candidate_sha256.is_none()
    );
    Ok(result.candidate)
}
fn remove(value: &mut Value, pointer: &str, field: &str) -> Result<(), Error> {
    value
        .pointer_mut(pointer)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::Invalid("fixture object absent".into()))?
        .remove(field);
    Ok(())
}

#[test]
fn preserves_protocol_in_exact_sso_owner_for_all_activities_and_identities() -> Result<(), Error> {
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
                    "source_field":"activity_id",
                    "reason":if activity == 0 {"unknown_value"} else {"unsupported"},
                }]);
            }
            let absent = match identity {
                "uid" => Some(("name", "name")),
                "name" => Some(("uid", "id")),
                _ => None,
            };
            if let Some((source, target)) = absent {
                remove(&mut raw, "/idp", source)?;
                remove(
                    &mut context,
                    "/ecspect/target/idp_source",
                    &format!("{source}_ref"),
                )?;
                remove(&mut context, "/service/target", target)?;
            }
            let candidate = project(&raw, &context)?
                .ok_or_else(|| Error::Invalid(format!("refused {activity}/{identity}")))?;
            let mut expected = context;
            expected["event"]["ecspect"]["identity_configuration"][1]["protocol_name"] =
                json!("Vendor Protocol Ω");
            assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
            assert_eq!(
                project(&raw, &expected)?.as_deref(),
                Some(candidate.as_str())
            );
            assert!(
                expected["event"]["ecspect"]["identity_configuration"][1]
                    .get("auth_protocol")
                    .is_none()
            );
        }
    }
    Ok(())
}

#[test]
fn refuses_foreign_identity_scim_role_invalid_references_and_conflicts() -> Result<(), Error> {
    for mutation in 0..11 {
        let (mut raw, mut context) = fixture()?;
        match mutation {
            0 => context["service"]["target"]["id"] = json!("foreign"),
            1 => context["service"]["target"]["name"] = json!("foreign"),
            2 => {
                context["ecspect"]["target"]["idp_source"]["sso_ref"] =
                    json!("/event/ecspect/identity_configuration/2")
            }
            3 => {
                context["ecspect"]["target"]["idp_source"]["sso_ref"] =
                    json!("/event/ecspect/identity_configuration/01")
            }
            4 => {
                context["ecspect"]["target"]["idp_source"]["sso_ref"] =
                    json!("/event/ecspect/identity_configuration/9")
            }
            5 => context["ecspect"]["target"]["idp_source"]["sso_ref"] = Value::Null,
            6 => {
                context["ecspect"]["target"]["idp_source"]["sso_ref"] =
                    json!("/event/ecspect/identity_configuration/1/protocol_name")
            }
            7 => {
                context["event"]["ecspect"]["identity_configuration"][1]["context"] = json!("scim")
            }
            8 => {
                remove(&mut raw, "/idp", "uid")?;
                remove(&mut raw, "/idp", "name")?;
            }
            9 => {
                remove(&mut context, "/ecspect/target/idp_source", "name_ref")?;
            }
            _ => {
                context["event"]["ecspect"]["identity_configuration"][1]["protocol_name"] =
                    json!("conflicting")
            }
        }
        assert!(
            project(&raw, &context)?.is_none(),
            "accepted mutation {mutation}"
        );
    }
    Ok(())
}

#[test]
fn distinguishes_absence_empty_text_null_and_nontext_without_inference() -> Result<(), Error> {
    let (mut raw, context) = fixture()?;
    raw["idp"]["sso"] = json!({});
    let candidate =
        project(&raw, &context)?.ok_or_else(|| Error::Invalid("absence refused".into()))?;
    assert_eq!(serde_json::from_str::<Value>(&candidate)?, context);
    for text in ["", " SAML ", "OIDC", "custom/V2 Ω"] {
        raw["idp"]["sso"]["protocol_name"] = json!(text);
        let result =
            project(&raw, &context)?.ok_or_else(|| Error::Invalid("text refused".into()))?;
        let mut expected = context.clone();
        expected["event"]["ecspect"]["identity_configuration"][1]["protocol_name"] = json!(text);
        assert_eq!(serde_json::from_str::<Value>(&result)?, expected);
    }
    for invalid in [Value::Null, json!(42), json!(true), json!([]), json!({})] {
        raw["idp"]["sso"]["protocol_name"] = invalid;
        assert!(project(&raw, &context)?.is_none());
    }
    Ok(())
}
