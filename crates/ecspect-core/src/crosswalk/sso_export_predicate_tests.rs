//! Exported predicates must describe the same associations the runtime enforces.
use super::*;

fn reference_rule() -> Result<Rule, Error> {
    Ok(serde_json::from_value(json!({
        "operation":"object_text", "association_id":"login", "source_field":"idp",
        "source_descend":["sso"], "source_object":"sso", "source_value_field":"login_endpoint",
        "target_path":"url.full", "target_object":"objects/native/url", "target_kind":"wildcard",
        "target_validation":"supplied_context", "target_encoding":"scalar", "witnesses":[],
        "reference_route":{
            "anchor":"ecspect.target.idp_source",
            "links":[
                {"binding":"inventory_idp_sso_ref", "reference":"sso_ref",
                 "owner":"event.ecspect.identity_configuration", "scope":["context","sso"]},
                {"binding":"identity_configuration_login_endpoint_ref", "reference":"login_endpoint_ref",
                 "owner":"url", "field":"full"}
            ],
            "identity":[
                {"source_field":"uid", "links":[{"binding":"inventory_idp_target_service_uid_ref",
                 "reference":"uid_ref", "owner":"service.target", "field":"id"}]},
                {"source_field":"name", "links":[{"binding":"inventory_idp_target_service_name_ref",
                 "reference":"name_ref", "owner":"service.target", "field":"name"}]}
            ]
        },
        "meaning":"Preserve the explicitly identified IdP login endpoint."
    }))?)
}

#[test]
fn exported_reference_condition_preserves_roles_and_all_identity_alternatives() -> Result<(), Error>
{
    let Rule::ObjectText(rule) = reference_rule()? else {
        return Err(invalid("text rule required"));
    };
    let (_, condition) = object_text_projection(
        &rule,
        &json!({"type":"url_t", "requirement":"optional"}),
        &rule.source_path(),
    );
    assert_eq!(condition["field"], "idp.sso.login_endpoint");
    assert_eq!(
        condition["association"],
        "explicit_source_anchor_with_native_references"
    );
    assert_eq!(
        condition["reference_route"],
        serde_json::to_value(&rule.reference_route)?
    );
    assert_eq!(
        condition["identity_presence"],
        "at_least_one_declared_alternative"
    );
    assert_eq!(
        condition["identity_match"],
        "all_supplied_source_alternatives"
    );
    assert_eq!(condition["unrelated_target_occurrences"], "preserved");
    assert_eq!(condition["parent_conversion"], "partial");
    assert_eq!(
        condition["source_validation"],
        "selected_parent_presence_and_text_shape_with_all_supplied_identity_alternatives"
    );
    Ok(())
}

#[test]
fn exported_reference_text_type_matches_official_ecs_type() -> Result<(), Error> {
    let Rule::ObjectText(rule) = reference_rule()? else {
        return Err(invalid("text rule required"));
    };
    let (kind, _) = object_text_projection(&rule, &json!({"type":"url_t"}), &rule.source_path());
    assert_eq!(kind, "wildcard");
    let ecs = crate::ecs::EcsReference::load()?;
    assert_eq!(ecs.field_type("url.full"), Some(kind));
    Ok(())
}

#[test]
fn ordinary_text_export_retains_its_exhaustive_bijection_contract() -> Result<(), Error> {
    let Rule::ObjectText(mut rule) = reference_rule()? else {
        return Err(invalid("text rule required"));
    };
    rule.reference_route = None;
    rule.target_kind = Default::default();
    let (kind, condition) =
        object_text_projection(&rule, &json!({"type":"string_t"}), &rule.source_path());
    assert_eq!(kind, "keyword");
    assert_eq!(condition["association"], "explicit_exhaustive_bijection");
    assert_eq!(
        condition["source_validation"],
        "selected_path_presence_and_text_shape_only"
    );
    assert!(condition.get("reference_route").is_none());
    assert!(condition.get("identity_match").is_none());
    Ok(())
}

#[test]
fn root_reference_export_does_not_claim_parent_presence_validation() -> Result<(), Error> {
    let Rule::ObjectText(mut rule) = reference_rule()? else {
        return Err(invalid("text rule required"));
    };
    let route = rule
        .reference_route
        .as_mut()
        .ok_or_else(|| invalid("reference route"))?;
    assert!(
        serde_json::to_value(&route)?
            .get("source_identity")
            .is_none()
    );
    route.source_identity = crate::conversion::ReferenceSourceIdentity::SelectedObject;
    rule.source_field = "actor".into();
    rule.source_descend.clear();
    rule.source_object = "actor".into();
    rule.source_value_field = "app_name".into();
    let (_, condition) = object_text_projection(
        &rule,
        &json!({"type":"string_t","requirement":"optional"}),
        &rule.source_path(),
    );
    assert_eq!(condition["field"], "actor.app_name");
    assert_eq!(
        condition["reference_route"]["source_identity"],
        "selected_object"
    );
    assert_eq!(
        condition["source_validation"],
        "selected_object_text_shape_and_explicit_independent_witnesses_only"
    );
    assert_eq!(
        condition["identity_presence"],
        "at_least_one_nonblank_declared_witness"
    );
    assert_eq!(
        condition["identity_match"],
        "all_supplied_source_alternatives"
    );
    assert_eq!(condition["parent_conversion"], "partial");
    Ok(())
}

#[test]
fn exported_source_agreement_keeps_both_paths_and_partial_scope() -> Result<(), Error> {
    let mut declaration = serde_json::to_value(reference_rule()?)?;
    declaration["reference_route"]["source_text_agreements"] = json!([
        {"left":["login_endpoint"],"right":["logout_endpoint"]}
    ]);
    let Rule::ObjectText(rule) = serde_json::from_value(declaration)? else {
        return Err(invalid("text rule required"));
    };
    let (_, condition) =
        object_text_projection(&rule, &json!({"type":"url_t"}), &rule.source_path());
    assert_eq!(
        condition["source_text_agreements"]["pairs"],
        serde_json::to_value(&rule.reference_route)?["source_text_agreements"]
    );
    assert_eq!(
        condition["source_text_agreements"]["comparison"],
        "exact_decoded_text_when_both_present"
    );
    assert_eq!(
        condition["source_text_agreements"]["scope"],
        "same_selected_source_occurrence"
    );
    assert_eq!(
        condition["source_text_agreements"]["null_or_wrong_shape"],
        "refused"
    );
    assert_eq!(condition["parent_conversion"], "partial");
    Ok(())
}

#[test]
fn exported_anchor_reference_keeps_original_event_selection_explicit() -> Result<(), Error> {
    let mut declaration = serde_json::to_value(reference_rule()?)?;
    declaration["reference_route"]["anchor_reference"] = json!({
        "binding":"event_actor_observation", "source":"ecspect.target.event.actor_observation_ref"});
    let Rule::ObjectText(rule) = serde_json::from_value(declaration)? else {
        return Err(invalid("text rule required"));
    };
    let (_, condition) =
        object_text_projection(&rule, &json!({"type":"string_t"}), &rule.source_path());
    assert_eq!(
        condition["anchor_reference"],
        json!({
        "binding":"event_actor_observation", "source":"ecspect.target.event.actor_observation_ref"})
    );
    assert_eq!(
        condition["reference_route"]["anchor_reference"],
        condition["anchor_reference"]
    );
    assert_eq!(
        condition["anchor_selection"],
        "same_canonical_owner_as_original_context_reference"
    );
    assert_eq!(condition["parent_conversion"], "partial");
    Ok(())
}

#[test]
fn local_presence_is_not_exported_as_identity_evidence() -> Result<(), Error> {
    let Rule::ObjectText(mut rule) = reference_rule()? else {
        return Err(invalid("text rule required"));
    };
    let route = rule
        .reference_route
        .as_mut()
        .ok_or_else(|| invalid("reference route"))?;
    route.links.clear();
    route.source_identity = crate::conversion::ReferenceSourceIdentity::SelectedObjectWithPresence;
    let (_, condition) =
        object_text_projection(&rule, &json!({"type":"string_t"}), &rule.source_path());
    assert_eq!(condition["presence_is_identity"], false);
    assert_eq!(
        condition["identity_presence"],
        "at_least_one_nonblank_declared_witness"
    );
    assert_eq!(
        condition["source_presence_scope"],
        "required_and_presence_constraint_members_only"
    );
    assert_eq!(
        condition["source_text_alias_validation"],
        "shape_only_not_lexical"
    );
    assert_eq!(condition["parent_conversion"], "partial");
    Ok(())
}
