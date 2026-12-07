//! Native reference chains on the real catalogue; not a full SSO conversion.
use ecspect_core::validation::{NativeReferenceChain as Chain, NativeReferenceLink as Link};
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{env, path::PathBuf, sync::OnceLock};

fn plan() -> Result<&'static ValidationPlan, Error> {
    static PLAN: OnceLock<Result<ValidationPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let root = env::var_os("ECSPECT_SSO_ROOT")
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

fn links(endpoint: &str) -> Vec<Link> {
    vec![
        Link {
            select_alternative: false,
            binding: "inventory_idp_sso_ref".into(),
            reference: "sso_ref".into(),
            owner: "event.ecspect.identity_configuration".into(),
            field: None,
            scope: Some(("context".into(), "sso".into())),
        },
        Link {
            select_alternative: false,
            binding: format!("identity_configuration_{endpoint}"),
            reference: endpoint.into(),
            owner: "url".into(),
            field: Some("full".into()),
            scope: None,
        },
    ]
}
fn chain(endpoint: &str) -> Result<Chain, Error> {
    Chain::compile(plan()?, "ecspect.target.idp_source", &links(endpoint))
}

fn fixture() -> Value {
    json!({"ecspect":{"target":{"idp_source":{"sso_ref":"/event/ecspect/identity_configuration/1"}}},
        "event":{"ecspect":{"identity_configuration":[
            {"context":"sso","login_endpoint_ref":"/url/1/full"},
            {"context":"sso","login_endpoint_ref":"/url/2/full","logout_endpoint_ref":"/url/0/full"}]}},
        "url":[{"full":"https://example.test/logout"},{"full":"https://foreign.test/login"},
            {"full":"https://example.test/login"}]})
}

#[test]
fn follows_explicit_roles_across_permuted_occurrences() -> Result<(), Error> {
    let bytes = serde_json::to_vec(&fixture())?;
    let document = RawDocument::parse(&bytes)?;
    let login = chain("login_endpoint_ref")?.resolve(&document, "/ecspect/target/idp_source")?;
    assert_eq!(login.pointer, "/url/2/full");
    assert_eq!(
        login.value.and_then(|v| v.string()),
        Some("https://example.test/login")
    );
    assert_eq!(
        login.references,
        [
            "/ecspect/target/idp_source/sso_ref",
            "/event/ecspect/identity_configuration/1/login_endpoint_ref"
        ]
    );
    let logout = chain("logout_endpoint_ref")?.resolve(&document, "/ecspect/target/idp_source")?;
    assert_eq!(logout.pointer, "/url/0/full");
    assert_eq!(
        logout.value.and_then(|v| v.string()),
        Some("https://example.test/logout")
    );
    Ok(())
}

#[test]
fn retains_absent_destination_for_projection_without_creating_or_changing_it() -> Result<(), Error>
{
    let mut value = fixture();
    value["url"][2] = json!({});
    let bytes = serde_json::to_vec(&value)?;
    let document = RawDocument::parse(&bytes)?;
    let result = chain("login_endpoint_ref")?.resolve(&document, "/ecspect/target/idp_source")?;
    assert_eq!(result.pointer, "/url/2/full");
    assert!(result.value.is_none());
    assert_eq!(
        document
            .root()
            .get("url")
            .and_then(|v| v.at(2))
            .and_then(|v| v.get("full"))
            .map(|v| v.kind()),
        None
    );
    Ok(())
}

#[test]
fn rejects_wrong_role_noncanonical_dangling_and_wrong_owner_references() -> Result<(), Error> {
    let chain = chain("login_endpoint_ref")?;
    for (path, bad) in [
        (
            "/event/ecspect/identity_configuration/1/context",
            json!("oauth"),
        ),
        (
            "/event/ecspect/identity_configuration/1/context",
            Value::Null,
        ),
        (
            "/ecspect/target/idp_source/sso_ref",
            json!("/event/ecspect/identity_configuration/01"),
        ),
        (
            "/ecspect/target/idp_source/sso_ref",
            json!("/event/ecspect/identity_configuration/9"),
        ),
        ("/ecspect/target/idp_source/sso_ref", json!("/url/1")),
        (
            "/event/ecspect/identity_configuration/1/login_endpoint_ref",
            json!("/url/02/full"),
        ),
        (
            "/event/ecspect/identity_configuration/1/login_endpoint_ref",
            json!("/url/2"),
        ),
        (
            "/event/ecspect/identity_configuration/1/login_endpoint_ref",
            json!("/url/2/full/"),
        ),
        (
            "/event/ecspect/identity_configuration/1/login_endpoint_ref",
            Value::Null,
        ),
    ] {
        let mut value = fixture();
        *value
            .pointer_mut(path)
            .ok_or_else(|| Error::Invalid("fixture path missing".into()))? = bad;
        let bytes = serde_json::to_vec(&value)?;
        assert!(
            chain
                .resolve(&RawDocument::parse(&bytes)?, "/ecspect/target/idp_source")
                .is_err(),
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn rejects_missing_or_foreign_anchor_and_null_owner() -> Result<(), Error> {
    let bytes = serde_json::to_vec(&fixture())?;
    let document = RawDocument::parse(&bytes)?;
    let chain = chain("login_endpoint_ref")?;
    for pointer in [
        "/ecspect/target",
        "/ecspect/target/idp_source/",
        "/url/0",
        "",
    ] {
        assert!(chain.resolve(&document, pointer).is_err());
    }
    for value in [json!({}), json!({"ecspect":{"target":{"idp_source":null}}})] {
        let bytes = serde_json::to_vec(&value)?;
        assert!(
            chain
                .resolve(&RawDocument::parse(&bytes)?, "/ecspect/target/idp_source")
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn preserves_exact_number_tokens_without_asserting_leaf_type_conformance() -> Result<(), Error> {
    let text = serde_json::to_string(&fixture())?
        .replace("\"https://example.test/login\"", "9007199254740993");
    let document = RawDocument::parse(text.as_bytes())?;
    let result = chain("login_endpoint_ref")?.resolve(&document, "/ecspect/target/idp_source")?;
    assert_eq!(
        result.value.and_then(|v| v.number_token()),
        Some("9007199254740993")
    );
    // Traversal preserves exact values; the enclosing text conversion must refuse this type.
    Ok(())
}

#[test]
fn bounds_hops_and_requires_a_single_terminal_field() -> Result<(), Error> {
    let mut declaration = links("login_endpoint_ref");
    declaration[1].field = None;
    assert!(Chain::compile(plan()?, "ecspect.target.idp_source", &declaration).is_err());
    declaration = links("login_endpoint_ref");
    declaration[1].scope = Some(("context".into(), "".into()));
    assert!(Chain::compile(plan()?, "ecspect.target.idp_source", &declaration).is_err());
    Ok(())
}

#[test]
fn compilation_refuses_missing_or_mismatched_native_authority() -> Result<(), Error> {
    for mutation in 0..5 {
        let mut declaration = links("login_endpoint_ref");
        match mutation {
            0 => declaration[0].binding = "missing".into(),
            1 => declaration[1].binding = "identity_configuration_logout_endpoint_ref".into(),
            2 => declaration[1].reference = "invented_endpoint_ref".into(),
            3 => declaration[1].field = Some("original".into()),
            _ => declaration[0].owner = "service.target".into(),
        }
        assert!(Chain::compile(plan()?, "ecspect.target.idp_source", &declaration).is_err());
    }
    Ok(())
}
#[test]
fn compilation_refuses_empty_overlong_or_nonterminal_field_chains() -> Result<(), Error> {
    assert!(Chain::compile(plan()?, "ecspect.target.idp_source", &[]).is_err());
    let mut declaration = links("login_endpoint_ref");
    declaration[0].field = Some("context".into());
    assert!(Chain::compile(plan()?, "ecspect.target.idp_source", &declaration).is_err());
    let mut overlong = Vec::new();
    for _ in 0..5 {
        overlong.extend(links("login_endpoint_ref"));
    }
    assert!(Chain::compile(plan()?, "ecspect.target.idp_source", &overlong).is_err());
    Ok(())
}
