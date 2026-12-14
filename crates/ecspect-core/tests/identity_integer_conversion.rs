//! Exact, role-specific SSO durations and SCIM request counts with decimal fallback.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
    raw_document::RawDocument,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs, path::PathBuf, sync::OnceLock};

const FIELDS: [(&str, &str, &str, usize); 3] = [
    ("sso", "duration_mins", "duration_minutes", 1),
    ("sso", "idle_timeout", "idle_timeout_minutes", 1),
    ("scim", "rate_limit", "rate_limit", 3),
];
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn plan() -> Result<&'static ConversionPlan, Error> {
    static PLAN: OnceLock<Result<ConversionPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let path = env::var_os("ECSPECT_IDENTITY_INTEGER_BINDING")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                root()
                    .join("correspondences/native/cloud_resources_inventory_identity_integers.ncl")
            });
        ConversionPlan::compile(&Catalogue::load(&root())?, &fs::read(path)?)
    })
    .as_ref()
    .map_err(|error| Error::Invalid(error.to_string()))
}
fn fixture() -> Result<(Value, Value), Error> {
    let raw = json!({"class_uid":5023,"activity_id":1,"idp":{"uid":"provider-1","name":"Provider",
        "sso":{"duration_mins":60,"idle_timeout":15},"scim":{"rate_limit":100}}});
    let mut context: Value = serde_json::from_slice(&fs::read(
        root().join("fixtures/original-size-states/cloud_resource_inventory.json"),
    )?)?;
    context["service"] = json!({"target":{"id":"provider-1","name":"Provider"}});
    context["ecspect"] = json!({"target":{"idp_source":{"binding":"target_service","service_ref":"/service/target",
        "uid_ref":"/service/target/id","name_ref":"/service/target/name",
        "sso_ref":"/event/ecspect/identity_configuration/1","scim_ref":"/event/ecspect/identity_configuration/3"}}});
    context["event"]["ecspect"] = json!({"identity_configuration":[
        {"context":"sso","duration_minutes":7},{"context":"sso"},
        {"context":"scim","rate_limit":9},{"context":"scim"}]});
    Ok((raw, context))
}
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
fn project(
    source: &[u8],
    context: &[u8],
    mutation: Option<usize>,
) -> Result<Option<String>, Error> {
    let doc = RawDocument::parse(source)?;
    let mut pairs: BTreeMap<_, _> = FIELDS
        .into_iter()
        .map(|(role, field, _, _)| {
            let present = doc
                .root()
                .get("idp")
                .and_then(|idp| idp.get(role))
                .is_some();
            (
                format!("{role}_{field}"),
                AssociationDeclaration {
                    source_sha256: hash(source),
                    context_sha256: hash(context),
                    pairs: if present {
                        vec![OccurrencePair {
                            source: format!("/idp/{role}"),
                            target: "/ecspect/target/idp_source".into(),
                        }]
                    } else {
                        vec![]
                    },
                },
            )
        })
        .collect();
    if let Some(mutation) = mutation {
        let declaration = pairs
            .get_mut("sso_duration_mins")
            .ok_or_else(|| Error::Invalid("fixture association missing".into()))?;
        match mutation {
            0 => declaration.source_sha256 = "0".repeat(64),
            1 => declaration.context_sha256 = "0".repeat(64),
            2 => declaration.pairs.clear(),
            3 => declaration.pairs.push(declaration.pairs[0].clone()),
            _ => declaration.pairs[0].target = "/event/ecspect/identity_configuration/1".into(),
        }
    }
    let result = plan()?.project_with_associations(source, context, &pairs)?;
    assert_eq!(result.original, source);
    assert_eq!(result.context, context);
    assert!(!result.report.complete_source_conversion);
    assert_eq!(result.candidate.is_none(), result.report.refusal.is_some());
    assert_eq!(
        result.report.candidate_sha256,
        result.candidate.as_ref().map(|s| hash(s.as_bytes()))
    );
    Ok(result.candidate)
}
fn encoded_project(source: &Value, context: &Value) -> Result<Option<String>, Error> {
    project(
        &serde_json::to_vec(source)?,
        &serde_json::to_vec(context)?,
        None,
    )
}
fn remove(value: &mut Value, path: &str, name: &str) -> Result<(), Error> {
    value
        .pointer_mut(path)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::Invalid("fixture owner missing".into()))?
        .remove(name);
    Ok(())
}

#[test]
fn exact_integer_fields_preserve_units_sign_and_one_representation() -> Result<(), Error> {
    for (role, source_field, target_field, index) in FIELDS {
        for (token, decimal) in [
            ("0", None),
            ("-1", None),
            ("6e1", None),
            ("60.000", None),
            ("-0e999999999999999999999", None),
            ("9007199254740993", None),
            ("9223372036854775807", None),
            ("-9223372036854775808", None),
            ("9223372036854775808", Some("9223372036854775808")),
            ("-9223372036854775809", Some("-9223372036854775809")),
            ("9.2233720368547758080e18", Some("9223372036854775808")),
        ] {
            let (mut raw, context) = fixture()?;
            raw["idp"][role][source_field] = json!("RAW_NUMBER");
            let input = serde_json::to_string(&raw)?.replace("\"RAW_NUMBER\"", token);
            let target = serde_json::to_vec(&context)?;
            let candidate = project(input.as_bytes(), &target, None)?.ok_or_else(|| {
                Error::Invalid(format!(
                    "valid integer refused: {role}/{source_field}/{token}"
                ))
            })?;
            let doc = RawDocument::parse(candidate.as_bytes())?;
            let configs = doc
                .root()
                .get("event")
                .and_then(|v| v.get("ecspect"))
                .and_then(|v| v.get("identity_configuration"))
                .ok_or_else(|| Error::Invalid("candidate configurations missing".into()))?;
            let owner = configs
                .at(index)
                .ok_or_else(|| Error::Invalid("candidate owner missing".into()))?;
            let alternate = format!("{target_field}_decimal");
            if let Some(text) = decimal {
                assert_eq!(owner.get(&alternate).and_then(|v| v.string()), Some(text));
                assert!(owner.get(target_field).is_none());
            } else {
                assert_eq!(
                    owner.get(target_field).and_then(|v| v.number_token()),
                    Some(token)
                );
                assert!(owner.get(&alternate).is_none());
            }
            assert_eq!(
                configs
                    .at(0)
                    .and_then(|v| v.get("duration_minutes"))
                    .and_then(|v| v.number_token()),
                Some("7")
            );
            assert_eq!(
                configs
                    .at(2)
                    .and_then(|v| v.get("rate_limit"))
                    .and_then(|v| v.number_token()),
                Some("9")
            );
            assert_eq!(
                project(input.as_bytes(), candidate.as_bytes(), None)?.as_deref(),
                Some(candidate.as_str())
            );
        }
    }
    Ok(())
}

#[test]
fn absent_values_refuse_either_stale_destination_without_publishing_other_edits()
-> Result<(), Error> {
    for (role, source_field, target_field, index) in FIELDS {
        let (mut raw, context) = fixture()?;
        remove(&mut raw, &format!("/idp/{role}"), source_field)?;
        assert!(encoded_project(&raw, &context)?.is_some());
        for (field, value) in [
            (target_field.to_owned(), json!(0)),
            (
                format!("{target_field}_decimal"),
                json!("9223372036854775808"),
            ),
        ] {
            let mut stale = context.clone();
            stale["event"]["ecspect"]["identity_configuration"][index][field] = value;
            assert!(encoded_project(&raw, &stale)?.is_none());
        }
    }
    Ok(())
}

#[test]
fn malformed_and_oversized_numbers_refuse_atomically() -> Result<(), Error> {
    for (role, source_field, _, _) in FIELDS {
        for invalid in [
            Value::Null,
            json!(true),
            json!("60"),
            json!(0.5),
            json!([60]),
            json!({}),
        ] {
            let (mut raw, context) = fixture()?;
            raw["idp"][role][source_field] = invalid;
            assert!(encoded_project(&raw, &context)?.is_none());
        }
        let (mut raw, context) = fixture()?;
        raw["idp"][role][source_field] = json!("RAW_NUMBER");
        let input = serde_json::to_string(&raw)?.replace("\"RAW_NUMBER\"", "1e32766");
        assert!(project(input.as_bytes(), &serde_json::to_vec(&context)?, None)?.is_none());
    }
    Ok(())
}

#[test]
fn identity_roles_references_and_alternate_conflicts_are_independent() -> Result<(), Error> {
    for mutation in 0..10 {
        let (raw, mut context) = fixture()?;
        match mutation {
            0 => context["service"]["target"]["id"] = json!("foreign"),
            1 => context["service"]["target"]["name"] = json!("foreign"),
            2 => {
                context["event"]["ecspect"]["identity_configuration"][1]["context"] = json!("scim")
            }
            3 => {
                context["ecspect"]["target"]["idp_source"]["sso_ref"] =
                    json!("/event/ecspect/identity_configuration/3")
            }
            4 => {
                context["ecspect"]["target"]["idp_source"]["scim_ref"] =
                    json!("/event/ecspect/identity_configuration/03")
            }
            5 => context["ecspect"]["target"]["idp_source"]["scim_ref"] = Value::Null,
            6 => {
                context["event"]["ecspect"]["identity_configuration"][1]["duration_minutes_decimal"] =
                    json!("60")
            }
            7 => {
                context["event"]["ecspect"]["identity_configuration"][1]["duration_minutes"] =
                    json!(61)
            }
            8 => {
                context["event"]["ecspect"]["identity_configuration"][3]["rate_limit_decimal"] =
                    json!("100")
            }
            _ => {
                context["event"]["ecspect"]["identity_configuration"][3]["rate_limit"] =
                    json!([100])
            }
        }
        assert!(
            encoded_project(&raw, &context)?.is_none(),
            "accepted mutation {mutation}"
        );
    }
    let (raw, context) = fixture()?;
    for mutation in 0..5 {
        assert!(
            project(
                &serde_json::to_vec(&raw)?,
                &serde_json::to_vec(&context)?,
                Some(mutation)
            )?
            .is_none()
        );
    }
    Ok(())
}

#[test]
fn optional_children_and_references_cannot_bypass_parent_identity() -> Result<(), Error> {
    for role in ["sso", "scim"] {
        let (mut raw, mut context) = fixture()?;
        remove(&mut raw, "/idp", role)?;
        assert!(encoded_project(&raw, &context)?.is_none());
        remove(
            &mut context,
            "/ecspect/target/idp_source",
            &format!("{role}_ref"),
        )?;
        assert!(encoded_project(&raw, &context)?.is_some());
        for identity in ["id", "name"] {
            let mut foreign = context.clone();
            foreign["service"]["target"][identity] = json!("foreign");
            assert!(encoded_project(&raw, &foreign)?.is_none());
        }
        let (raw, mut context) = fixture()?;
        remove(
            &mut context,
            "/ecspect/target/idp_source",
            &format!("{role}_ref"),
        )?;
        assert!(encoded_project(&raw, &context)?.is_none());
    }
    Ok(())
}

#[test]
fn all_activity_routes_preserve_configuration_without_inventing_success() -> Result<(), Error> {
    for activity in [0, 1, 2, 99] {
        for identity in ["uid", "name", "both"] {
            let (mut raw, mut context) = fixture()?;
            raw["activity_id"] = json!(activity);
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
                let (field, native) = if identity == "uid" {
                    ("name", "name")
                } else {
                    ("uid", "id")
                };
                remove(&mut raw, "/idp", field)?;
                remove(&mut context, "/service/target", native)?;
                remove(
                    &mut context,
                    "/ecspect/target/idp_source",
                    &format!("{field}_ref"),
                )?;
            }
            let candidate = encoded_project(&raw, &context)?
                .ok_or_else(|| Error::Invalid("valid activity refused".into()))?;
            let mut expected = context;
            expected["event"]["ecspect"]["identity_configuration"][1] =
                json!({"context":"sso","duration_minutes":60,"idle_timeout_minutes":15});
            expected["event"]["ecspect"]["identity_configuration"][3] =
                json!({"context":"scim","rate_limit":100});
            assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
        }
    }
    Ok(())
}

#[test]
fn both_absent_configurations_still_verify_every_supplied_parent_identity() -> Result<(), Error> {
    let (mut raw, mut context) = fixture()?;
    for role in ["sso", "scim"] {
        remove(&mut raw, "/idp", role)?;
        remove(
            &mut context,
            "/ecspect/target/idp_source",
            &format!("{role}_ref"),
        )?;
    }
    let accepted = encoded_project(&raw, &context)?
        .ok_or_else(|| Error::Invalid("matching parent without configurations refused".into()))?;
    assert_eq!(serde_json::from_str::<Value>(&accepted)?, context);
    for identity in ["id", "name"] {
        let mut foreign = context.clone();
        foreign["service"]["target"][identity] = json!("foreign");
        assert!(
            encoded_project(&raw, &foreign)?.is_none(),
            "absent children bypassed {identity} identity"
        );
    }
    Ok(())
}
