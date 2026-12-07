//! Fast regression checks for the ECS authority carried by exported text mappings.
use super::*;
use crate::{ecs::EcsReference, snapshot::Snapshot};
use std::collections::BTreeMap;

fn text_rule(target: &str) -> Result<Rule, Error> {
    Ok(serde_json::from_value(json!({
        "operation":"object_text","association_id":"reference","source_field":"osint",
        "source_descend":[],"source_object":"osint","source_value_field":"src_url",
        "target_path":target,"target_object":"objects/native/indicator",
        "target_validation":"supplied_context","target_encoding":"singleton_array",
        "witnesses":[{"source_depth":0,"source_field":"value","target_depth":0,"target_field":"name"}],
        "meaning":"Preserve the source reference URL in the explicitly associated indicator."
    }))?)
}
fn inputs() -> Snapshot {
    Snapshot {
        sha256: "a".repeat(64),
        files: BTreeMap::from([("reference/ecs/9.5.0.ncl".into(), "b".repeat(64))]),
        bytes: 0,
    }
}
#[test]
fn text_fields_export_ecs_authority_for_primary_and_enriched_occurrences() -> Result<(), Error> {
    let ecs = EcsReference::load()?;
    for target in [
        "threat.indicator.reference",
        "threat.enrichments.indicator.reference",
    ] {
        let authority = field_authority(&text_rule(target)?, target, &ecs, &inputs())?
            .ok_or_else(|| invalid("missing text ECS authority"))?;
        assert_eq!(authority["reference"], "reference/ecs/9.5.0.ncl");
        assert_eq!(authority["reference_sha256"], "b".repeat(64));
        assert_eq!(authority["field"], target);
        assert_eq!(authority["type"], "keyword");
        assert_eq!(authority["many"], false);
        assert_eq!(authority["allowed_values"], json!([]));
        assert_eq!(authority["source_sha256"], ecs.source_sha256);
    }
    Ok(())
}
#[test]
fn text_ecs_authority_requires_the_export_input_reference_pin() -> Result<(), Error> {
    let ecs = EcsReference::load()?;
    let target = "threat.indicator.reference";
    let mut snapshot = inputs();
    snapshot.files.clear();
    assert!(field_authority(&text_rule(target)?, target, &ecs, &snapshot).is_err());
    Ok(())
}
#[test]
fn custom_text_targets_do_not_claim_official_ecs_authority() -> Result<(), Error> {
    let ecs = EcsReference::load()?;
    let target = "threat.indicator.ecspect.example.reference";
    assert!(field_authority(&text_rule(target)?, target, &ecs, &inputs())?.is_none());
    Ok(())
}

#[test]
fn text_array_predicates_preserve_cardinality_order_and_separate_identity() -> Result<(), Error> {
    let mut raw = serde_json::to_value(text_rule("ecspect.target.email_source.to_mailboxes")?)?;
    raw["source_encoding"] = json!({"kind":"text_array"});
    raw["target_encoding"] = json!("array");
    raw["reference_route"] = json!({"anchor":"ecspect.target.email_source","links":[],
        "owner_field":"to_mailboxes","source_identity":"selected_object_with_presence",
        "identity":[{"source_field":"message_uid","links":[]} ]});
    let Rule::ObjectText(rule) = serde_json::from_value(raw)? else {
        return Err(invalid("expected text rule"));
    };
    let attr = json!({"type":"string_t","is_array":true,"requirement":"optional"});
    let (kind, condition) = object_text_projection(&rule, &attr, "email.to_mailboxes");
    assert_eq!(kind, "keyword");
    for (key, expected) in [
        ("type", json!("string_array")),
        ("element_type", json!("string")),
        ("transformation", json!("array")),
        ("source_encoding", json!({"kind":"text_array"})),
        ("target_equivalence", json!("exact_ordered_text_array")),
        ("order", json!("preserved")),
        ("duplicates", json!("preserved")),
        ("empty_collection", json!("preserved")),
        ("empty", json!("preserved")),
        ("null", json!("refused")),
        ("missing", json!("absent_unless_required")),
        ("presence_is_identity", json!(false)),
        ("parent_conversion", json!("partial")),
        (
            "source_validation",
            json!("selected_owner_presence_and_text_array_shape_with_independent_witnesses"),
        ),
        ("shared_target", json!("same_ordered_text_array_or_refused")),
    ] {
        assert_eq!(condition[key], expected, "predicate {key}");
    }
    Ok(())
}

#[test]
fn direct_array_csv_describes_presence_membership_and_native_lexical_limit() -> Result<(), Error> {
    let mut raw = serde_json::to_value(text_rule("email.ecspect.from_mailboxes.values")?)?;
    raw["source_encoding"] = json!({"kind":"text_array"});
    raw["target_encoding"] = json!("array");
    raw["source_value_field"] = json!("from_mailboxes");
    raw["source_array_member"] = json!("from_mailbox");
    raw["witnesses"] = json!([{"source_depth":0,"source_field":"message_uid","target_depth":1,"target_field":"message_id"}]);
    raw["target_wrapper_per_source"] = json!(true);
    raw["target_scope"] = json!({"field":"binding","value":"mailbox_display"});
    let Rule::ObjectText(rule) = serde_json::from_value(raw)? else {
        return Err(invalid("text rule expected"));
    };
    let (_, v) = object_text_projection(
        &rule,
        &json!({"type":"email_t","is_array":true,"requirement":"optional"}),
        "email.from_mailboxes",
    );
    assert_eq!(v["declared_source_type"], "email_t");
    assert_eq!(
        v["source_selection"],
        json!({"when_field_present":"from_mailboxes","absent_owners":"excluded_and_reported","null":"present_then_refused"})
    );
    assert_eq!(
        v["source_array_member"]["when_both_present"],
        "exact_decoded_text_membership"
    );
    assert_eq!(
        v["source_array_member"]["array_absent"],
        "companion_shape_still_checked"
    );
    assert_eq!(v["lexical_value_validation"], "selected_native_target");
    assert_eq!(v["empty"], "subject_to_native_target_constraints");
    assert_eq!(v["target_equivalence"], "exact_ordered_text_array");
    assert_eq!(
        v["association"],
        "explicit_exhaustive_bijection_within_target_scope"
    );
    Ok(())
}
