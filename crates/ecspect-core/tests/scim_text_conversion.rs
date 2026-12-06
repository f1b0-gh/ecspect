//! Conditional SCIM text conversion through an explicitly referenced owner.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs, path::PathBuf, sync::OnceLock};

fn root() -> PathBuf {
    env::var_os("ECSPECT_SCIM_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}
fn binding() -> PathBuf {
    env::var_os("ECSPECT_SCIM_BINDING")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            root().join("correspondences/native/cloud_resources_inventory_scim_text.ncl")
        })
}
fn plan() -> Result<&'static ConversionPlan, Error> {
    static PLAN: OnceLock<Result<ConversionPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| ConversionPlan::compile(&Catalogue::load(&root())?, &fs::read(binding())?))
        .as_ref()
        .map_err(|e| Error::Invalid(e.to_string()))
}
fn fixture() -> Result<(Value, Value), Error> {
    let raw = json!({"class_uid":5023,"activity_id":1,"idp":{"uid":"provider-1","name":"Provider",
        "scim":{"protocol_name":"OAuth2","error_message":"reported failure: détail","version":"SCIM 2.0"}}});
    let mut context: Value = serde_json::from_slice(&fs::read(
        root().join("fixtures/original-size-states/cloud_resource_inventory.json"),
    )?)?;
    context["service"] = json!({"target":{"id":"provider-1","name":"Provider"}});
    context["ecspect"] = json!({"target":{"idp_source":{"binding":"target_service","service_ref":"/service/target",
        "uid_ref":"/service/target/id","name_ref":"/service/target/name","scim_ref":"/event/ecspect/identity_configuration/1"}}});
    context["event"]["ecspect"] = json!({"identity_configuration":[
        {"context":"scim","protocol_name":"unrelated","error_message":"keep","protocol_version":"other"},
        {"context":"scim"}, {"context":"sso","protocol_name":"SAML"}]});
    Ok((raw, context))
}
fn project(raw: &Value, context: &Value) -> Result<Option<String>, Error> {
    let source = serde_json::to_vec(raw)?;
    let target = serde_json::to_vec(context)?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let associations: BTreeMap<_, _> = ["protocol_name", "error_message", "version"]
        .into_iter()
        .map(|name| {
            (
                name.into(),
                AssociationDeclaration {
                    source_sha256: hash(&source),
                    context_sha256: hash(&target),
                    pairs: if raw.pointer("/idp/scim").is_some() {
                        vec![OccurrencePair {
                            source: "/idp/scim".into(),
                            target: "/ecspect/target/idp_source".into(),
                        }]
                    } else {
                        vec![]
                    },
                },
            )
        })
        .collect();
    let run = plan()?.project_with_associations(&source, &target, &associations)?;
    assert_eq!(run.original, source);
    assert_eq!(run.context, target);
    assert!(!run.report.complete_source_conversion);
    assert_eq!(run.candidate.is_none(), run.report.refusal.is_some());
    assert_eq!(
        run.candidate.is_none(),
        run.report.candidate_sha256.is_none()
    );
    Ok(run.candidate)
}
fn remove(value: &mut Value, path: &str, name: &str) -> Result<(), Error> {
    value
        .pointer_mut(path)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::Invalid("fixture object missing".into()))?
        .remove(name);
    Ok(())
}
#[test]
fn preserves_three_text_fields_for_every_activity_and_identity_alternative() -> Result<(), Error> {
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
                    "source_field":"activity_id", "reason":if activity == 0 {"unknown_value"} else {"unsupported"}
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
            expected["event"]["ecspect"]["identity_configuration"][1] = json!({"context":"scim",
                "protocol_name":"OAuth2", "error_message":"reported failure: détail", "protocol_version":"SCIM 2.0"});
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
fn rejects_foreign_identity_wrong_role_and_invalid_owner_references() -> Result<(), Error> {
    for mutation in 0..10 {
        let (mut raw, mut context) = fixture()?;
        match mutation {
            0 => context["service"]["target"]["id"] = json!("foreign"),
            1 => context["service"]["target"]["name"] = json!("foreign"),
            2 => {
                context["ecspect"]["target"]["idp_source"]["scim_ref"] =
                    json!("/event/ecspect/identity_configuration/2")
            }
            3 => {
                context["ecspect"]["target"]["idp_source"]["scim_ref"] =
                    json!("/event/ecspect/identity_configuration/01")
            }
            4 => {
                context["ecspect"]["target"]["idp_source"]["scim_ref"] =
                    json!("/event/ecspect/identity_configuration/9")
            }
            5 => context["ecspect"]["target"]["idp_source"]["scim_ref"] = Value::Null,
            6 => {
                context["ecspect"]["target"]["idp_source"]["scim_ref"] =
                    json!("/event/ecspect/identity_configuration/1/protocol_name")
            }
            7 => context["event"]["ecspect"]["identity_configuration"][1]["context"] = json!("sso"),
            8 => {
                remove(&mut raw, "/idp", "uid")?;
                remove(&mut raw, "/idp", "name")?;
            }
            _ => {
                remove(&mut context, "/ecspect/target/idp_source", "name_ref")?;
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
fn absent_empty_null_and_conflicting_values_remain_distinct() -> Result<(), Error> {
    let (mut raw, context) = fixture()?;
    raw["idp"]["scim"] = json!({});
    let candidate =
        project(&raw, &context)?.ok_or_else(|| Error::Invalid("absent fields refused".into()))?;
    assert_eq!(serde_json::from_str::<Value>(&candidate)?, context);
    for field in ["protocol_name", "error_message", "version"] {
        for value in [Value::Null, json!(42), json!([]), json!({})] {
            let mut source = raw.clone();
            source["idp"]["scim"][field] = value;
            assert!(project(&source, &context)?.is_none());
        }
    }
    let (raw, mut context) = fixture()?;
    context["event"]["ecspect"]["identity_configuration"][1]["protocol_name"] = json!("different");
    assert!(project(&raw, &context)?.is_none());
    Ok(())
}
