//! Explicit object reference authority plus a separately validated text member.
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
    .map_err(|e| Error::Invalid(e.to_string()))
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
fn chain() -> Result<Chain, Error> {
    Chain::compile_owner_field(
        plan()?,
        "ecspect.target.idp_source",
        &links(),
        "protocol_name",
    )
}
fn fixture() -> Value {
    json!({"ecspect":{"target":{"idp_source":{"scim_ref":"/event/ecspect/identity_configuration/1"}}},
        "event":{"ecspect":{"identity_configuration":[{"context":"scim","protocol_name":"unrelated"},
            {"context":"scim","protocol_name":"OAuth2"},{"context":"sso","protocol_name":"SAML"}]}}})
}
#[test]
fn object_authority_does_not_implicitly_become_field_authority() -> Result<(), Error> {
    assert!(Chain::compile(plan()?, "ecspect.target.idp_source", &links()).is_err());
    let raw = serde_json::to_vec(&fixture())?;
    let doc = RawDocument::parse(&raw)?;
    let resolved = chain()?.resolve(&doc, "/ecspect/target/idp_source")?;
    assert_eq!(
        resolved.pointer,
        "/event/ecspect/identity_configuration/1/protocol_name"
    );
    assert_eq!(resolved.value.and_then(|v| v.string()), Some("OAuth2"));
    assert_eq!(resolved.references, ["/ecspect/target/idp_source/scim_ref"]);
    let mut field_ref = links();
    field_ref[0].field = Some("protocol_name".into());
    assert!(Chain::compile(plan()?, "ecspect.target.idp_source", &field_ref).is_err());
    assert!(
        Chain::compile_owner_field(
            plan()?,
            "ecspect.target.idp_source",
            &field_ref,
            "protocol_name"
        )
        .is_err()
    );
    Ok(())
}
#[test]
fn rejects_undeclared_nontext_noncanonical_and_unbounded_projections() -> Result<(), Error> {
    for field in [
        "",
        "unknown",
        "native",
        "group_provisioning_enabled",
        "rate_limit",
        "protocol_name.child",
        "bad\nfield",
    ] {
        assert!(
            Chain::compile_owner_field(plan()?, "ecspect.target.idp_source", &links(), field)
                .is_err(),
            "accepted {field}"
        );
    }
    assert!(
        Chain::compile_owner_field(plan()?, "ecspect.target.idp_source", &[], "protocol_name")
            .is_err()
    );
    let nine = vec![links()[0].clone(); 9];
    assert!(
        Chain::compile_owner_field(plan()?, "ecspect.target.idp_source", &nine, "protocol_name")
            .is_err()
    );
    let mut wrong = links();
    wrong[0].binding = "inventory_idp_sso_ref".into();
    assert!(
        Chain::compile_owner_field(
            plan()?,
            "ecspect.target.idp_source",
            &wrong,
            "protocol_name"
        )
        .is_err()
    );
    Ok(())
}
#[test]
fn refuses_wrong_role_dangling_field_reference_and_noncanonical_owner() -> Result<(), Error> {
    let chain = chain()?;
    for pointer in [
        "/event/ecspect/identity_configuration/2",
        "/event/ecspect/identity_configuration/01",
        "/event/ecspect/identity_configuration/9",
        "/event/ecspect/identity_configuration/1/protocol_name",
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
fn absent_leaf_missing_reference_and_null_reference_are_distinct() -> Result<(), Error> {
    let chain = chain()?;
    let mut context = fixture();
    context["event"]["ecspect"]["identity_configuration"][1] = json!({"context":"scim"});
    let raw = serde_json::to_vec(&context)?;
    let doc = RawDocument::parse(&raw)?;
    let result = chain.resolve(&doc, "/ecspect/target/idp_source")?;
    assert!(result.value.is_none());
    assert_eq!(
        result.pointer,
        "/event/ecspect/identity_configuration/1/protocol_name"
    );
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

#[test]
fn owner_text_requires_its_actual_variant() -> Result<(), Error> {
    for field in ["error_message", "protocol_version"] {
        Chain::compile_owner_field(plan()?, "ecspect.target.idp_source", &links(), field)?;
        for role in [None, Some("sso"), Some("unknown")] {
            let mut route = links();
            route[0].scope = role.map(|role| ("context".into(), role.into()));
            assert!(
                Chain::compile_owner_field(plan()?, "ecspect.target.idp_source", &route, field)
                    .is_err()
            );
        }
    }
    Ok(())
}
