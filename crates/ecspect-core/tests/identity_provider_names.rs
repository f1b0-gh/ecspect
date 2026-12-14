//! Provider ownership is established by exact configuration references, never by text equality.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair, Rule},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs, path::PathBuf, sync::OnceLock};

fn root() -> PathBuf {
    env::var_os("ECSPECT_PROVIDER_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}
fn plan(role: &str) -> Result<&'static ConversionPlan, Error> {
    static SSO: OnceLock<Result<ConversionPlan, Error>> = OnceLock::new();
    static SCIM: OnceLock<Result<ConversionPlan, Error>> = OnceLock::new();
    let stored = if role == "sso" { &SSO } else { &SCIM };
    stored
        .get_or_init(|| {
            let suffix = if env::var_os("ECSPECT_PROVIDER_BASELINE").is_some() {
                "text"
            } else {
                "provider"
            };
            ConversionPlan::load(
                &Catalogue::load(&root())?,
                &format!("ocsf.cloud_resources_inventory_info.{role}_{suffix}"),
            )
        })
        .as_ref()
        .map_err(|e| Error::Invalid(e.to_string()))
}
fn fixture(role: &str) -> Result<(Value, Value), Error> {
    let mut raw =
        json!({"class_uid":5023,"activity_id":1,"idp":{"uid":"provider-1","name":"IdP identity"}});
    raw["idp"][role] = json!({"vendor_name":"Service vendor Ω"});
    let mut context: Value = serde_json::from_slice(&fs::read(
        root().join("fixtures/original-size-states/cloud_resource_inventory.json"),
    )?)?;
    context["service"] = json!({"target":{"id":"provider-1","name":"IdP identity"}});
    context["ecspect"] = json!({"target":{"idp_source":{
        "binding":"target_service","service_ref":"/service/target",
        "uid_ref":"/service/target/id","name_ref":"/service/target/name"}}});
    context["ecspect"]["target"]["idp_source"][format!("{role}_ref")] =
        json!("/event/ecspect/identity_configuration/1");
    context["event"]["ecspect"] = json!({"identity_configuration":[
        {"context":role,"provider_name_ref":"/organization/0/name"},
        {"context":role,"provider_name_ref":"/organization/2/name"}]});
    context["organization"] = json!([
        {"name":"Unrelated vendor","ecspect":{"context":{"role":"identity_configuration_provider"}}},
        {"name":"Service vendor Ω","ecspect":{"context":{"role":"associated_organization"}}},
        {"ecspect":{"context":{"role":"identity_configuration_provider"}}}
    ]);
    Ok((raw, context))
}
fn project(role: &str, raw: &Value, context: &Value) -> Result<Option<String>, Error> {
    let source = serde_json::to_vec(raw)?;
    let target = serde_json::to_vec(context)?;
    let hash = |v: &[u8]| {
        Sha256::digest(v)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let pairs = if raw["idp"].get(role).is_some() {
        vec![OccurrencePair {
            source: format!("/idp/{role}"),
            target: "/ecspect/target/idp_source".into(),
        }]
    } else {
        vec![]
    };
    let associations: BTreeMap<_, _> = plan(role)?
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
                    context_sha256: hash(&target),
                    pairs: pairs.clone(),
                },
            ))
        })
        .collect();
    let run = plan(role)?.project_with_associations(&source, &target, &associations)?;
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
fn remove(v: &mut Value, pointer: &str, field: &str) -> Result<(), Error> {
    v.pointer_mut(pointer)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::Invalid("fixture object absent".into()))?
        .remove(field);
    Ok(())
}
#[test]
fn provider_name_follows_configuration_for_every_activity_and_identity() -> Result<(), Error> {
    for role in ["sso", "scim"] {
        for activity in [0, 1, 2, 99] {
            for identity in ["uid", "name", "both"] {
                let (mut raw, mut context) = fixture(role)?;
                raw["activity_id"] = json!(activity);
                if activity == 99 {
                    raw["activity_name"] = json!("Discovered");
                }
                context["event"]["action"] = json!(match activity {
                    0 => "unknown",
                    2 => "collect",
                    99 => "Discovered",
                    _ => "log",
                });
                if matches!(activity, 0 | 99) {
                    context["event"]["kind"] = json!("event");
                    context["ecspect"]["normalization"]["unmapped"] = json!([{"source_field":"activity_id","reason":if activity==0 {"unknown_value"} else {"unsupported"}}]);
                }
                if identity != "both" {
                    let (source, target) = if identity == "uid" {
                        ("name", "name")
                    } else {
                        ("uid", "id")
                    };
                    remove(&mut raw, "/idp", source)?;
                    remove(&mut context, "/service/target", target)?;
                    remove(
                        &mut context,
                        "/ecspect/target/idp_source",
                        &format!("{source}_ref"),
                    )?;
                }
                let result = project(role, &raw, &context)?.ok_or_else(|| {
                    Error::Invalid(format!(
                        "provider projection refused {role}/{activity}/{identity}"
                    ))
                })?;
                let mut expected = context;
                expected["organization"][2]["name"] = json!("Service vendor Ω");
                assert_eq!(
                    serde_json::from_str::<Value>(&result)?,
                    expected,
                    "provider name did not reach its explicit organization"
                );
                assert_eq!(
                    project(role, &raw, &expected)?.as_deref(),
                    Some(result.as_str())
                );
            }
        }
    }
    Ok(())
}
#[test]
fn provider_projection_refuses_foreign_identity_wrong_role_and_conflicts() -> Result<(), Error> {
    for role in ["sso", "scim"] {
        for mutation in 0..12 {
            let (mut raw, mut context) = fixture(role)?;
            match mutation {
                0 => context["service"]["target"]["id"] = json!("foreign"),
                1 => context["service"]["target"]["name"] = json!("foreign"),
                2 => {
                    context["event"]["ecspect"]["identity_configuration"][1]["context"] =
                        json!(if role == "sso" { "scim" } else { "sso" })
                }
                3 => {
                    context["organization"][2]["ecspect"]["context"]["role"] =
                        json!("associated_organization")
                }
                4 => {
                    context["event"]["ecspect"]["identity_configuration"][1]["provider_name_ref"] =
                        json!("/organization/02/name")
                }
                5 => {
                    context["event"]["ecspect"]["identity_configuration"][1]["provider_name_ref"] =
                        json!("/organization/9/name")
                }
                6 => {
                    context["event"]["ecspect"]["identity_configuration"][1]["provider_name_ref"] =
                        json!("/organization/2")
                }
                7 => {
                    context["event"]["ecspect"]["identity_configuration"][1]["provider_name_ref"] =
                        Value::Null
                }
                8 => context["organization"][2]["name"] = json!("conflicting vendor"),
                9 => {
                    remove(&mut raw, "/idp", "uid")?;
                    remove(&mut raw, "/idp", "name")?;
                }
                10 => {
                    remove(&mut context, "/ecspect/target/idp_source", "name_ref")?;
                }
                _ => {
                    context["ecspect"]["target"]["idp_source"][format!("{role}_ref")] =
                        json!("/event/ecspect/identity_configuration/0")
                }
            }
            assert!(
                project(role, &raw, &context)?.is_none(),
                "accepted {role} mutation {mutation}"
            );
        }
    }
    Ok(())
}
#[test]
fn provider_values_preserve_text_and_refuse_non_text() -> Result<(), Error> {
    for role in ["sso", "scim"] {
        for text in ["", "  Vendor  ", "Ω / fournisseur", "42"] {
            let (mut raw, context) = fixture(role)?;
            raw["idp"][role]["vendor_name"] = json!(text);
            let output = project(role, &raw, &context)?
                .ok_or_else(|| Error::Invalid("provider text refused".into()))?;
            let mut expected = context;
            expected["organization"][2]["name"] = json!(text);
            assert_eq!(serde_json::from_str::<Value>(&output)?, expected);
        }
        for value in [Value::Null, json!(42), json!(true), json!([]), json!({})] {
            let (mut raw, context) = fixture(role)?;
            raw["idp"][role]["vendor_name"] = value;
            assert!(
                project(role, &raw, &context)?.is_none(),
                "accepted non-text {role}"
            );
        }
    }
    Ok(())
}
#[test]
fn provider_absence_and_missing_reference_do_not_invent_or_keep_a_projection() -> Result<(), Error>
{
    for role in ["sso", "scim"] {
        let (mut raw, mut context) = fixture(role)?;
        remove(&mut raw, &format!("/idp/{role}"), "vendor_name")?;
        remove(
            &mut context,
            "/event/ecspect/identity_configuration/1",
            "provider_name_ref",
        )?;
        context["organization"]
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("organization fixture absent".into()))?
            .pop();
        let candidate = project(role, &raw, &context)?
            .ok_or_else(|| Error::Invalid("absent provider value refused".into()))?;
        assert_eq!(serde_json::from_str::<Value>(&candidate)?, context);
        remove(&mut raw, "/idp", role)?;
        remove(
            &mut context,
            "/ecspect/target/idp_source",
            &format!("{role}_ref"),
        )?;
        let candidate = project(role, &raw, &context)?
            .ok_or_else(|| Error::Invalid("absent optional configuration refused".into()))?;
        assert_eq!(serde_json::from_str::<Value>(&candidate)?, context);

        let (mut raw, mut context) = fixture(role)?;
        remove(&mut raw, &format!("/idp/{role}"), "vendor_name")?;
        context["organization"][2]["name"] = json!("stale provider");
        assert!(
            project(role, &raw, &context)?.is_none(),
            "kept source-less provider {role}"
        );
        let (raw, mut context) = fixture(role)?;
        remove(
            &mut context,
            "/event/ecspect/identity_configuration/1",
            "provider_name_ref",
        )?;
        assert!(
            project(role, &raw, &context)?.is_none(),
            "invented provider reference {role}"
        );
        let (mut raw, context) = fixture(role)?;
        raw["idp"][role] = Value::Null;
        assert!(
            project(role, &raw, &context)?.is_none(),
            "accepted null configuration {role}"
        );
    }
    Ok(())
}

#[test]
fn independent_configurations_do_not_reassign_each_others_vendor() -> Result<(), Error> {
    for role in ["sso", "scim"] {
        let other = if role == "sso" { "scim" } else { "sso" };
        let (mut raw, mut context) = fixture(role)?;
        raw["idp"][other] = json!({"vendor_name":"Unrelated vendor"});
        context["event"]["ecspect"]["identity_configuration"][0]["context"] = json!(other);
        context["ecspect"]["target"]["idp_source"][format!("{other}_ref")] =
            json!("/event/ecspect/identity_configuration/0");
        let candidate = project(role, &raw, &context)?.ok_or_else(|| {
            Error::Invalid("two independent provider configurations refused".into())
        })?;
        let mut expected = context;
        expected["organization"][2]["name"] = json!("Service vendor Ω");
        assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
    }
    Ok(())
}
