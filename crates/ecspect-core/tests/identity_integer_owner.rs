//! Integer resolution preserves native owner authority and exact JSON numbers.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{
        NativeReferenceChain as Chain, NativeReferenceLink as Link, Selection, ValidationPlan,
    },
};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::OnceLock};

fn plan() -> Result<&'static ValidationPlan, Error> {
    static PLAN: OnceLock<Result<ValidationPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| {
        ValidationPlan::compile(
            &Catalogue::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))?,
            &Selection::State {
                definition: "states/cloud_resource_inventory".into(),
            },
        )
    })
    .as_ref()
    .map_err(|error| Error::Invalid(error.to_string()))
}
fn links(role: &str) -> Vec<Link> {
    vec![Link {
        select_alternative: false,
        binding: format!("inventory_idp_{role}_ref"),
        reference: format!("{role}_ref"),
        owner: "event.ecspect.identity_configuration".into(),
        field: None,
        scope: Some(("context".into(), role.into())),
    }]
}
fn chain(role: &str, field: &str) -> Result<Chain, Error> {
    Chain::compile_owner_integer(plan()?, "ecspect.target.idp_source", &links(role), field)
}
fn fixture(role: &str) -> Value {
    let mut value = json!({"@timestamp":"2026-11-24T12:00:00Z", "event":{"kind":"asset", "action":"log",
        "dataset":"qualification.state.context", "ecspect":{"identity_configuration":[
            {"context":"scim", "rate_limit":7}, {"context":role},
            {"context":"sso", "duration_minutes":15}]}},
        "cloud":{"provider":"observed-provider", "account":{"id":"observed-account"}},
        "service":{"target":{"id":"provider-1", "name":"Provider"}},
        "ecspect":{"target":{"idp_source":{"binding":"target_service",
            "service_ref":"/service/target", "uid_ref":"/service/target/id",
            "name_ref":"/service/target/name"}}}});
    value["ecspect"]["target"]["idp_source"][format!("{role}_ref")] =
        json!("/event/ecspect/identity_configuration/1");
    value
}
const FIELDS: [(&str, &str); 3] = [
    ("sso", "duration_minutes"),
    ("sso", "idle_timeout_minutes"),
    ("scim", "rate_limit"),
];

#[test]
fn declared_integer_members_resolve_only_the_addressed_owner() -> Result<(), Error> {
    for (role, field) in FIELDS {
        let route = chain(role, field)?;
        for value in [0, -1, 60, i64::MIN, i64::MAX] {
            let mut context = fixture(role);
            context["event"]["ecspect"]["identity_configuration"][1][field] = json!(value);
            let raw = serde_json::to_vec(&context)?;
            let document = RawDocument::parse(&raw)?;
            assert!(plan()?.validate(&document).structure_valid());
            let found = route.resolve(&document, "/ecspect/target/idp_source")?;
            assert_eq!(
                found.pointer,
                format!("/event/ecspect/identity_configuration/1/{field}")
            );
            assert_eq!(
                found
                    .value
                    .and_then(|node| node.number())
                    .and_then(|n| n.as_i64()),
                Some(value)
            );
            assert_eq!(
                found.references,
                [format!("/ecspect/target/idp_source/{role}_ref")]
            );
        }
    }
    Ok(())
}

#[test]
fn integer_admission_does_not_accept_text_booleans_or_undeclared_members() -> Result<(), Error> {
    for (role, field) in [
        ("scim", "group_provisioning_enabled"),
        ("scim", "protocol_version"),
        ("sso", "protocol_name"),
        ("sso", "duration_minutes_decimal"),
        ("sso", "missing"),
        ("sso", "duration_minutes.child"),
        ("sso", ""),
    ] {
        assert!(chain(role, field).is_err(), "accepted {role}/{field}");
    }
    for (role, field) in FIELDS {
        assert!(
            Chain::compile_owner_field(plan()?, "ecspect.target.idp_source", &links(role), field)
                .is_err()
        );
        assert!(
            Chain::compile_owner_boolean(plan()?, "ecspect.target.idp_source", &links(role), field)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn typed_resolution_requires_exact_binding_and_selected_configuration_role() -> Result<(), Error> {
    for (role, field) in FIELDS {
        chain(role, field)?;
        for mutation in 0..8 {
            let mut route = links(role);
            match mutation {
                0 => route[0].scope = None,
                1 => {
                    route[0].scope = Some((
                        "context".into(),
                        if role == "sso" { "scim" } else { "sso" }.into(),
                    ))
                }
                2 => route[0].scope = Some(("context".into(), "unknown".into())),
                3 => route[0].binding = "inventory_idp_missing_ref".into(),
                4 => route[0].owner = "service.target".into(),
                5 => route[0].field = Some(field.into()),
                6 => route.clear(),
                _ => route = vec![route[0].clone(); 9],
            }
            assert!(
                Chain::compile_owner_integer(plan()?, "ecspect.target.idp_source", &route, field)
                    .is_err()
            );
        }
    }
    Ok(())
}

#[test]
fn owner_resolution_rejects_foreign_roles_and_noncanonical_array_references() -> Result<(), Error> {
    for (role, field) in FIELDS {
        let route = chain(role, field)?;
        for pointer in [
            "/event/ecspect/identity_configuration/01",
            "/event/ecspect/identity_configuration/9",
            "/event/ecspect/identity_configuration/1/rate_limit",
            "/ecspect/target/idp_source",
        ] {
            let mut context = fixture(role);
            context["ecspect"]["target"]["idp_source"][format!("{role}_ref")] = json!(pointer);
            let raw = serde_json::to_vec(&context)?;
            assert!(
                route
                    .resolve(&RawDocument::parse(&raw)?, "/ecspect/target/idp_source")
                    .is_err()
            );
        }
        let mut context = fixture(role);
        context["event"]["ecspect"]["identity_configuration"][1]["context"] =
            json!(if role == "sso" { "scim" } else { "sso" });
        let raw = serde_json::to_vec(&context)?;
        assert!(
            route
                .resolve(&RawDocument::parse(&raw)?, "/ecspect/target/idp_source")
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn missing_member_and_missing_reference_remain_distinct_from_null() -> Result<(), Error> {
    for (role, field) in FIELDS {
        let route = chain(role, field)?;
        let mut context = fixture(role);
        let raw = serde_json::to_vec(&context)?;
        assert!(
            route
                .resolve(&RawDocument::parse(&raw)?, "/ecspect/target/idp_source")?
                .value
                .is_none()
        );
        context["ecspect"]["target"]["idp_source"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture anchor missing".into()))?
            .remove(&format!("{role}_ref"));
        let raw = serde_json::to_vec(&context)?;
        assert!(
            route
                .resolve_optional(&RawDocument::parse(&raw)?, "/ecspect/target/idp_source")?
                .is_none()
        );
        context["ecspect"]["target"]["idp_source"][format!("{role}_ref")] = Value::Null;
        let raw = serde_json::to_vec(&context)?;
        assert!(
            route
                .resolve_optional(&RawDocument::parse(&raw)?, "/ecspect/target/idp_source")
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn exact_numbers_survive_resolution_but_invalid_values_cannot_be_published() -> Result<(), Error> {
    for (role, field) in FIELDS {
        let route = chain(role, field)?;
        let mut context = fixture(role);
        context["event"]["ecspect"]["identity_configuration"][1][field] = json!("RAW_NUMBER");
        let template = serde_json::to_string(&context)?;
        for (literal, valid) in [
            ("9007199254740993", true),
            ("6e1", true),
            ("-0", true),
            ("9223372036854775808", false),
            ("-9223372036854775809", false),
            ("0.5", false),
            ("true", false),
            ("\"60\"", false),
            ("null", false),
            ("[60]", false),
            ("{}", false),
        ] {
            let raw = template.replace("\"RAW_NUMBER\"", literal);
            let document = RawDocument::parse(raw.as_bytes())?;
            let found = route.resolve(&document, "/ecspect/target/idp_source")?;
            let node = found
                .value
                .ok_or_else(|| Error::Invalid("resolved member missing".into()))?;
            if literal.starts_with(['-', '0', '6', '9']) {
                assert_eq!(node.number_token(), Some(literal));
            }
            assert_eq!(
                plan()?.validate(&document).structure_valid(),
                valid,
                "{role}/{field}: {literal}"
            );
        }
    }
    Ok(())
}
