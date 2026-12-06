//! Exact reference authority is separate from value and whole-event validation.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    model::relations::ValueType,
    raw_document::RawDocument,
    validation::{SchemaCompiler, SchemaPlan, Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, env, path::PathBuf};

fn schema(value: Value) -> Result<SchemaPlan, Error> {
    SchemaCompiler::new(BTreeMap::new())?.compile(serde_json::from_value(value)?)
}

#[test]
fn exact_primitive_binding_refuses_foreign_names_paths_and_domains() -> Result<(), Error> {
    let plan = schema(json!({"format_version":1,
        "fields":{"message":{"cardinality":"scalar"},"user.id":{"cardinality":"scalar"}},
        "record_references":{"identity":{"source":"message","target":{"root":"user.id","value_type":"string"}}}}))?;
    plan.check_reference_binding("identity", "message", "user.id", Some(ValueType::String))?;
    for (name, input, output, kind) in [
        ("missing", "message", "user.id", Some(ValueType::String)),
        ("identity", "user.name", "user.id", Some(ValueType::String)),
        ("identity", "message", "user.name", Some(ValueType::String)),
        ("identity", "message", "user.id", Some(ValueType::Number)),
        ("identity", "message", "user.id", None),
    ] {
        assert!(
            plan.check_reference_binding(name, input, output, kind)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn object_binding_is_not_an_implicit_primitive_projection() -> Result<(), Error> {
    let plan = schema(json!({"format_version":1,
        "fields":{"message":{"cardinality":"scalar"},"user":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}}},
        "record_references":{"owner":{"source":"message","target":"user","requires":["name"]}}}))?;
    plan.check_reference_binding("owner", "message", "user", None)?;
    assert!(
        plan.check_reference_binding("owner", "message", "user", Some(ValueType::String))
            .is_err()
    );
    assert!(
        plan.check_reference_binding("owner", "message", "user.name", Some(ValueType::String))
            .is_err()
    );
    Ok(())
}

#[test]
fn multiple_target_alternatives_are_not_narrowed_silently() -> Result<(), Error> {
    let plan = schema(json!({"format_version":1,
        "fields":{"message":{"cardinality":"scalar"},"user.id":{"cardinality":"scalar"},"group.id":{"cardinality":"scalar"}},
        "record_references":{"identity":{"source":"message","target":{"root":"user.id","value_type":"string",
            "alternatives":[{"root":"group.id","value_type":"string"}]}}}}))?;
    for target in ["user.id", "group.id"] {
        assert!(
            plan.check_reference_binding("identity", "message", target, Some(ValueType::String))
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn conditional_reference_authority_keeps_runtime_variant_validation() -> Result<(), Error> {
    let plan = schema(json!({"format_version":1,"fields":{
        "user":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}},
            "variant":{"field":"name","required":true,"cases":{
                "sso":{"fields":{"id":{"cardinality":"scalar"}}},"other":{"forbidden":["id"]}}}},
        "url":{"cardinality":"array","fields":{"full":{"cardinality":"scalar"}}}},
        "record_references":{"endpoint":{"source":{"root":"user","variant":"sso","descend":[{"field":"id"}]},
            "target":{"root":"url","descend":[{"field":"full"}],"value_type":"string"}}}}))?;
    plan.check_reference_binding("endpoint", "user.id", "url.full", Some(ValueType::String))?;
    for (tag, valid) in [("sso", true), ("other", false)] {
        let bytes = serde_json::to_vec(
            &json!({"user":[{"name":tag,"id":"/url/0/full"}],"url":[{"full":"https://example.test"}]}),
        )?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&bytes)?).is_empty(),
            valid
        );
    }
    Ok(())
}

#[test]
fn maintained_sso_chain_edges_have_native_reference_authority() -> Result<(), Error> {
    let root = env::var_os("ECSPECT_SSO_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/cloud_resource_inventory".into(),
        },
    )?;
    plan.check_reference_binding(
        "inventory_idp_sso_ref",
        "ecspect.target.idp_source.sso_ref",
        "event.ecspect.identity_configuration",
        None,
    )?;
    for endpoint in ["login", "logout", "metadata"] {
        let name = format!("identity_configuration_{endpoint}_endpoint_ref");
        let field = format!("event.ecspect.identity_configuration.{endpoint}_endpoint_ref");
        plan.check_reference_binding(&name, &field, "url.full", Some(ValueType::String))?;
        assert!(
            plan.check_reference_binding(&name, &field, "url.original", Some(ValueType::String))
                .is_err()
        );
    }
    assert!(
        plan.check_reference_binding(
            "inventory_idp_sso_ref",
            "ecspect.target.idp_source.sso_ref",
            "service.target",
            None
        )
        .is_err()
    );
    Ok(())
}
