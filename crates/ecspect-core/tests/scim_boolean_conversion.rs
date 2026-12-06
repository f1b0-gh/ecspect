//! Two independently witnessed SCIM configuration flags, never an execution outcome.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs, path::PathBuf, sync::OnceLock};
const FIELDS: [(&str, &str); 2] = [
    (
        "is_group_provisioning_enabled",
        "group_provisioning_enabled",
    ),
    ("is_user_provisioning_enabled", "user_provisioning_enabled"),
];
fn root() -> PathBuf {
    env::var_os("ECSPECT_SCIM_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}
fn plan() -> Result<&'static ConversionPlan, Error> {
    static PLAN: OnceLock<Result<ConversionPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let file = env::var_os("ECSPECT_SCIM_BOOLEAN_BINDING")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                root().join("correspondences/native/cloud_resources_inventory_scim_booleans.ncl")
            });
        ConversionPlan::compile(&Catalogue::load(&root())?, &fs::read(file)?)
    })
    .as_ref()
    .map_err(|error| Error::Invalid(error.to_string()))
}
fn fixture() -> Result<(Value, Value), Error> {
    let raw = json!({"class_uid":5023,"activity_id":1,"idp":{"uid":"provider-1","name":"Provider",
        "scim":{"is_group_provisioning_enabled":false,"is_user_provisioning_enabled":true}}});
    let mut context: Value = serde_json::from_slice(&fs::read(
        root().join("fixtures/original-size-states/cloud_resource_inventory.json"),
    )?)?;
    context["service"] = json!({"target":{"id":"provider-1","name":"Provider"}});
    context["ecspect"] = json!({"target":{"idp_source":{"binding":"target_service","service_ref":"/service/target",
        "uid_ref":"/service/target/id","name_ref":"/service/target/name","scim_ref":"/event/ecspect/identity_configuration/1"}}});
    context["event"]["ecspect"] = json!({"identity_configuration":[
        {"context":"scim","group_provisioning_enabled":true,"user_provisioning_enabled":false},
        {"context":"scim"},{"context":"sso","protocol_name":"SAML"}]});
    Ok((raw, context))
}
fn project(raw: &Value, context: &Value, mutate: Option<usize>) -> Result<Option<String>, Error> {
    let source = serde_json::to_vec(raw)?;
    let target = serde_json::to_vec(context)?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let mut pairs: BTreeMap<_, _> = FIELDS
        .into_iter()
        .map(|(name, _)| {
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
    if let Some(mutation) = mutate {
        let declaration = pairs
            .get_mut("is_group_provisioning_enabled")
            .ok_or_else(|| Error::Invalid("test association missing".into()))?;
        match mutation {
            0 => declaration.source_sha256 = "0".repeat(64),
            1 => declaration.context_sha256 = "0".repeat(64),
            2 => declaration.pairs.clear(),
            3 => declaration.pairs.push(declaration.pairs[0].clone()),
            _ => declaration.pairs[0].target = "/event/ecspect/identity_configuration/1".into(),
        }
    }
    let result = plan()?.project_with_associations(&source, &target, &pairs)?;
    assert_eq!(result.original, source);
    assert_eq!(result.context, target);
    assert!(!result.report.complete_source_conversion);
    assert_eq!(result.candidate.is_none(), result.report.refusal.is_some());
    assert_eq!(
        result.candidate.is_none(),
        result.report.candidate_sha256.is_none()
    );
    Ok(result.candidate)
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
fn preserves_boolean_pairs_on_all_activity_routes_and_identity_alternatives() -> Result<(), Error> {
    for activity in [0, 1, 2, 99] {
        for identity in ["uid", "name", "both"] {
            for (group, user) in [(false, false), (false, true), (true, false), (true, true)] {
                let (mut raw, mut context) = fixture()?;
                raw["activity_id"] = json!(activity);
                raw["idp"]["scim"] = json!({"is_group_provisioning_enabled":group,"is_user_provisioning_enabled":user});
                context["event"]["action"] = json!(match activity {
                    2 => "collect",
                    0 => "unknown",
                    99 => "Discovered",
                    _ => "log",
                });
                if activity == 99 {
                    raw["activity_name"] = json!("Discovered");
                }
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
                let candidate = project(&raw, &context, None)?.ok_or_else(|| {
                    Error::Invalid(format!("valid flags refused {activity}/{identity}"))
                })?;
                let mut expected = context;
                expected["event"]["ecspect"]["identity_configuration"][1] = json!({"context":"scim","group_provisioning_enabled":group,"user_provisioning_enabled":user});
                assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
                assert_eq!(
                    project(&raw, &expected, None)?.as_deref(),
                    Some(candidate.as_str())
                );
            }
        }
    }
    Ok(())
}
#[test]
fn optional_flags_remain_absent_and_missing_owner_does_not_create_a_default() -> Result<(), Error> {
    for (source, target) in FIELDS {
        let (mut raw, context) = fixture()?;
        remove(&mut raw, "/idp/scim", source)?;
        let candidate = project(&raw, &context, None)?
            .ok_or_else(|| Error::Invalid("optional flag refused".into()))?;
        let result: Value = serde_json::from_str(&candidate)?;
        assert!(
            result["event"]["ecspect"]["identity_configuration"][1]
                .get(target)
                .is_none()
        );
    }
    let (mut raw, mut context) = fixture()?;
    raw["idp"]["scim"] = json!({});
    assert_eq!(
        project(&raw, &context, None)?
            .map(|s| serde_json::from_str::<Value>(&s))
            .transpose()?,
        Some(context.clone())
    );
    remove(&mut raw, "/idp", "scim")?;
    remove(&mut context, "/ecspect/target/idp_source", "scim_ref")?;
    assert_eq!(
        project(&raw, &context, None)?
            .map(|s| serde_json::from_str::<Value>(&s))
            .transpose()?,
        Some(context)
    );
    Ok(())
}
#[test]
fn malformed_source_values_and_paths_refuse_without_a_partial_candidate() -> Result<(), Error> {
    for (source, _) in FIELDS {
        for invalid in [
            Value::Null,
            json!(0),
            json!(1),
            json!("false"),
            json!("true"),
            json!([]),
            json!([true]),
            json!({}),
        ] {
            let (mut raw, context) = fixture()?;
            raw["idp"]["scim"][source] = invalid;
            assert!(project(&raw, &context, None)?.is_none());
        }
    }
    for path in ["/idp", "/idp/scim"] {
        for invalid in [Value::Null, json!([]), json!(false)] {
            let (mut raw, context) = fixture()?;
            *raw.pointer_mut(path)
                .ok_or_else(|| Error::Invalid("fixture path missing".into()))? = invalid;
            assert!(project(&raw, &context, None)?.is_none());
        }
    }
    Ok(())
}
#[test]
fn foreign_identity_roles_references_and_conflicting_targets_refuse_atomically() -> Result<(), Error>
{
    for mutation in 0..12 {
        let (raw, mut context) = fixture()?;
        match mutation {
            0 => context["service"]["target"]["id"] = json!("foreign"),
            1 => context["service"]["target"]["name"] = json!("foreign"),
            2 => context["event"]["ecspect"]["identity_configuration"][1]["context"] = json!("sso"),
            3 => {
                context["ecspect"]["target"]["idp_source"]["scim_ref"] =
                    json!("/event/ecspect/identity_configuration/2")
            }
            4 => {
                context["ecspect"]["target"]["idp_source"]["scim_ref"] =
                    json!("/event/ecspect/identity_configuration/01")
            }
            5 => {
                context["ecspect"]["target"]["idp_source"]["scim_ref"] =
                    json!("/event/ecspect/identity_configuration/99")
            }
            6 => context["ecspect"]["target"]["idp_source"]["scim_ref"] = Value::Null,
            7 => {
                context["event"]["ecspect"]["identity_configuration"][1]["group_provisioning_enabled"] =
                    json!(true)
            }
            8 => {
                context["event"]["ecspect"]["identity_configuration"][1]["user_provisioning_enabled"] =
                    json!(false)
            }
            9 => {
                context["event"]["ecspect"]["identity_configuration"][1]["group_provisioning_enabled"] =
                    json!("false")
            }
            10 => {
                context["event"]["ecspect"]["identity_configuration"][1]["group_provisioning_enabled"] =
                    Value::Null
            }
            _ => context["event"]["kind"] = json!("invalid-kind"),
        }
        assert!(
            project(&raw, &context, None)?.is_none(),
            "accepted mutation {mutation}"
        );
    }
    Ok(())
}
#[test]
fn association_hashes_and_exact_occurrence_pairs_cannot_be_substituted() -> Result<(), Error> {
    let (raw, context) = fixture()?;
    for mutation in 0..5 {
        assert!(project(&raw, &context, Some(mutation))?.is_none());
    }
    Ok(())
}

#[test]
fn absent_scim_still_checks_supplied_parent_identity_when_anchor_exists() -> Result<(), Error> {
    let (mut raw, mut context) = fixture()?;
    remove(&mut raw, "/idp", "scim")?;
    remove(&mut context, "/ecspect/target/idp_source", "scim_ref")?;
    assert!(project(&raw, &context, None)?.is_some());
    for field in ["id", "name"] {
        let mut foreign = context.clone();
        foreign["service"]["target"][field] = json!("foreign identity");
        assert!(
            project(&raw, &foreign, None)?.is_none(),
            "absent child bypassed {field} witness"
        );
    }
    Ok(())
}

#[test]
fn missing_flags_refuse_existing_target_booleans_without_publishing_other_edits()
-> Result<(), Error> {
    for (source, target) in FIELDS {
        for value in [false, true] {
            let (mut raw, mut context) = fixture()?;
            remove(&mut raw, "/idp/scim", source)?;
            assert!(project(&raw, &context, None)?.is_some());
            context["event"]["ecspect"]["identity_configuration"][1][target] = json!(value);
            assert!(
                project(&raw, &context, None)?.is_none(),
                "missing {source} adopted {value}"
            );
        }
    }
    Ok(())
}

#[test]
fn source_child_and_target_reference_cannot_be_removed_independently() -> Result<(), Error> {
    let (mut raw, mut context) = fixture()?;
    remove(&mut context, "/ecspect/target/idp_source", "scim_ref")?;
    assert!(project(&raw, &context, None)?.is_none());
    (raw, context) = fixture()?;
    remove(&mut raw, "/idp", "scim")?;
    assert!(project(&raw, &context, None)?.is_none());
    remove(&mut context, "/ecspect/target/idp_source", "scim_ref")?;
    assert!(project(&raw, &context, None)?.is_some());
    Ok(())
}

#[test]
fn distinct_boolean_rules_cannot_write_the_same_destination() -> Result<(), Error> {
    let declaration = fs::read_to_string(
        root().join("correspondences/native/cloud_resources_inventory_scim_booleans.ncl"),
    )?;
    let original = r#"field "is_user_provisioning_enabled" "user_provisioning_enabled""#;
    assert_eq!(declaration.matches(original).count(), 1);
    let duplicate = declaration.replace(
        original,
        r#"field "is_user_provisioning_enabled" "group_provisioning_enabled""#,
    );
    assert!(matches!(
        ConversionPlan::compile(&Catalogue::load(&root())?, duplicate.as_bytes()),
        Err(Error::Invalid(reason)) if reason == "invalid, duplicate or overlapping conversion target"
    ));
    Ok(())
}
