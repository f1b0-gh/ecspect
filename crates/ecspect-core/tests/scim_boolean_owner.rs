//! Typed boolean projection inside the independently referenced SCIM owner.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{
        NativeReferenceChain as Chain, NativeReferenceLink as Link, Selection, ValidationPlan,
    },
};
use serde_json::{Value, json};
use std::{env, path::PathBuf, sync::OnceLock};

fn plan() -> Result<&'static ValidationPlan, Error> {
    static PLAN: OnceLock<Result<ValidationPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let root = env::var_os("ECSPECT_SCIM_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
        ValidationPlan::compile(
            &Catalogue::load(&root)?,
            &Selection::State {
                definition: "states/cloud_resource_inventory".into(),
            },
        )
    })
    .as_ref()
    .map_err(|error| Error::Invalid(error.to_string()))
}
fn links() -> Vec<Link> {
    vec![Link {
        select_alternative: false,
        binding: "inventory_idp_scim_ref".into(),
        reference: "scim_ref".into(),
        owner: "event.ecspect.identity_configuration".into(),
        field: None,
        scope: Some(("context".into(), "scim".into())),
    }]
}
fn chain(field: &str) -> Result<Chain, Error> {
    Chain::compile_owner_boolean(plan()?, "ecspect.target.idp_source", &links(), field)
}
fn fixture() -> Value {
    json!({"@timestamp":"2026-11-20T12:00:00Z", "event":{"kind":"asset", "action":"log",
        "dataset":"qualification.state.context", "ecspect":{"identity_configuration":[
            {"context":"scim", "group_provisioning_enabled":true}, {"context":"scim"},
            {"context":"sso", "protocol_name":"SAML"}]}},
        "cloud":{"provider":"observed-provider", "account":{"id":"observed-account"}},
        "service":{"target":{"id":"provider-1", "name":"Provider"}},
        "ecspect":{"target":{"idp_source":{"binding":"target_service",
            "service_ref":"/service/target", "uid_ref":"/service/target/id",
            "name_ref":"/service/target/name", "scim_ref":"/event/ecspect/identity_configuration/1"}}}})
}
#[test]
fn both_booleans_keep_false_true_and_exact_owner_occurrences() -> Result<(), Error> {
    for field in ["group_provisioning_enabled", "user_provisioning_enabled"] {
        let chain = chain(field)?;
        for value in [false, true] {
            let mut context = fixture();
            context["event"]["ecspect"]["identity_configuration"][1][field] = json!(value);
            let raw = serde_json::to_vec(&context)?;
            let doc = RawDocument::parse(&raw)?;
            assert!(plan()?.validate(&doc).structure_valid());
            let result = chain.resolve(&doc, "/ecspect/target/idp_source")?;
            assert_eq!(
                result.pointer,
                format!("/event/ecspect/identity_configuration/1/{field}")
            );
            assert_eq!(result.value.and_then(|node| node.boolean()), Some(value));
            assert_eq!(result.references, ["/ecspect/target/idp_source/scim_ref"]);
        }
    }
    Ok(())
}
#[test]
fn boolean_admission_does_not_widen_text_or_reference_authority() -> Result<(), Error> {
    for field in [
        "protocol_name",
        "protocol_version",
        "rate_limit",
        "unknown",
        "native",
        "",
        "group_provisioning_enabled.child",
        "bad\nfield",
    ] {
        assert!(chain(field).is_err(), "accepted {field}");
    }
    for field in ["group_provisioning_enabled", "user_provisioning_enabled"] {
        assert!(
            Chain::compile_owner_field(plan()?, "ecspect.target.idp_source", &links(), field)
                .is_err()
        );
        let mut field_reference = links();
        field_reference[0].field = Some(field.into());
        assert!(
            Chain::compile_owner_boolean(
                plan()?,
                "ecspect.target.idp_source",
                &field_reference,
                field
            )
            .is_err()
        );
    }
    assert!(Chain::compile(plan()?, "ecspect.target.idp_source", &links()).is_err());
    Ok(())
}
#[test]
fn requires_selected_scim_variant_and_declared_bounded_object_hops() -> Result<(), Error> {
    for field in ["group_provisioning_enabled", "user_provisioning_enabled"] {
        chain(field)?;
        for scope in [
            None,
            Some(("context".into(), "sso".into())),
            Some(("context".into(), "unknown".into())),
        ] {
            let mut route = links();
            route[0].scope = scope;
            assert!(
                Chain::compile_owner_boolean(plan()?, "ecspect.target.idp_source", &route, field)
                    .is_err()
            );
        }
        for mutation in 0..4 {
            let mut route = links();
            match mutation {
                0 => route[0].binding = "inventory_idp_sso_ref".into(),
                1 => route[0].owner = "service.target".into(),
                2 => route.clear(),
                _ => route = vec![route[0].clone(); 9],
            }
            assert!(
                Chain::compile_owner_boolean(plan()?, "ecspect.target.idp_source", &route, field)
                    .is_err()
            );
        }
    }
    Ok(())
}
#[test]
fn boolean_owner_resolution_refuses_foreign_roles_and_noncanonical_targets() -> Result<(), Error> {
    let chain = chain("group_provisioning_enabled")?;
    for pointer in [
        "/event/ecspect/identity_configuration/2",
        "/event/ecspect/identity_configuration/01",
        "/event/ecspect/identity_configuration/9",
        "/event/ecspect/identity_configuration/1/group_provisioning_enabled",
        "/ecspect/target/idp_source",
    ] {
        let mut context = fixture();
        context["ecspect"]["target"]["idp_source"]["scim_ref"] = json!(pointer);
        let raw = serde_json::to_vec(&context)?;
        assert!(
            chain
                .resolve(&RawDocument::parse(&raw)?, "/ecspect/target/idp_source")
                .is_err()
        );
    }
    Ok(())
}
#[test]
fn resolution_preserves_absence_and_leaves_value_validation_to_native_plan() -> Result<(), Error> {
    let chain = chain("group_provisioning_enabled")?;
    let mut context = fixture();
    let raw = serde_json::to_vec(&context)?;
    assert!(
        chain
            .resolve(&RawDocument::parse(&raw)?, "/ecspect/target/idp_source")?
            .value
            .is_none()
    );
    for invalid in [
        Value::Null,
        json!("false"),
        json!(0),
        json!([true]),
        json!({}),
    ] {
        context["event"]["ecspect"]["identity_configuration"][1]["group_provisioning_enabled"] =
            invalid;
        let raw = serde_json::to_vec(&context)?;
        let doc = RawDocument::parse(&raw)?;
        assert!(
            chain
                .resolve(&doc, "/ecspect/target/idp_source")?
                .value
                .is_some()
        );
        assert!(!plan()?.validate(&doc).structure_valid());
    }
    context["ecspect"]["target"]["idp_source"] = json!({});
    let raw = serde_json::to_vec(&context)?;
    assert!(
        chain
            .resolve_optional(&RawDocument::parse(&raw)?, "/ecspect/target/idp_source")?
            .is_none()
    );
    context["ecspect"]["target"]["idp_source"]["scim_ref"] = Value::Null;
    let raw = serde_json::to_vec(&context)?;
    assert!(
        chain
            .resolve_optional(&RawDocument::parse(&raw)?, "/ecspect/target/idp_source")
            .is_err()
    );
    Ok(())
}
