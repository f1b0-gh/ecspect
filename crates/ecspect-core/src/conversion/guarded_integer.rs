//! Signed scalar facts tied to an independently identified owner and activity.
use super::{
    Error, GuardedIntegerRule, RecordGroup, Refusal, Route, Rule, SourceObjectSelector, invalid,
    object_integer, record_groups, source_text,
};
use crate::{
    ecs::EcsReference,
    packages::{ObservationState, retirement::observe},
    raw_document::{Kind, RawNode},
    validation::ValidationPlan,
};
use serde_json::Value;
use std::collections::BTreeSet;

fn name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

pub(super) fn check_declaration(rule: &GuardedIntegerRule) -> Result<(), Error> {
    if rule.source_owner.is_empty()
        || rule.source_owner.len() > 32
        || !rule.source_owner.iter().all(|s| name(s))
        || !name(&rule.source_object)
        || !name(&rule.source_identity)
        || rule.source_activities.is_empty()
        || rule.source_activities.len() > 64
        || rule.source_activities.iter().collect::<BTreeSet<_>>().len()
            != rule.source_activities.len()
        || rule.target_identity.len() > 1024
        || rule.target_identity.split('.').count() > 32
        || !rule.target_identity.split('.').all(name)
        || rule.target_identity == rule.target_path
        || rule.target_identity.rsplit_once('.').map(|p| p.0).is_none()
        || rule.target_identity.rsplit_once('.').map(|p| p.0)
            != rule.target_path.rsplit_once('.').map(|p| p.0)
    {
        return Err(invalid(
            "guarded integer requires bounded activities and independent same-owner identity",
        ));
    }
    Ok(())
}

pub(super) fn check_source(
    rule: &GuardedIntegerRule,
    reference: &Value,
    class: &str,
    activities: &BTreeSet<u64>,
) -> Result<bool, Error> {
    if !rule
        .source_activities
        .iter()
        .all(|id| activities.contains(id))
    {
        return Err(invalid(
            "guarded integer activity outside pinned source vocabulary",
        ));
    }
    let attr = &reference["classes"][class]["attributes"][&rule.source_field];
    if !matches!(attr["type"].as_str(), Some("integer_t" | "long_t"))
        || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        || attr.get("enum").is_some()
        || !matches!(
            attr["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        )
    {
        return Err(invalid(
            "guarded integer requires scalar unenumerated source integer with explicit presence",
        ));
    }
    let selector = SourceObjectSelector::from_reference(
        reference,
        class,
        &rule
            .source_owner
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    )?;
    if !selector.is_singleton()
        || selector.object_type() != rule.source_object
        || !source_text::scalar(
            reference,
            &reference["objects"][&rule.source_object]["attributes"][&rule.source_identity],
        )
    {
        return Err(invalid(
            "guarded integer requires a scalar declared source owner and text identity",
        ));
    }
    Ok(attr["requirement"] == "required")
}

pub(super) fn check_route(
    rule: &GuardedIntegerRule,
    route: &Route,
    plan: &ValidationPlan,
    rules: &[Rule],
    groups: &[RecordGroup],
    reference: &EcsReference,
) -> Result<bool, Error> {
    let active = route
        .source_activities
        .iter()
        .filter(|id| rule.source_activities.contains(id))
        .count();
    if active != 0 && active != route.source_activities.len() {
        return Err(invalid(
            "guarded integer route mixes permitted and forbidden source activities",
        ));
    }
    object_integer::independent(&rule.target_identity, rules)?;
    if groups
        .iter()
        .flat_map(RecordGroup::owned_paths)
        .any(|path| record_groups::overlaps(path, &rule.target_identity))
    {
        return Err(invalid(
            "guarded integer identity cannot be created by a record group",
        ));
    }
    if active == 0 {
        // Projection still refuses a supplied value or any preexisting managed target.
        return Ok(false);
    }
    // Native ECS keywords may admit arrays in general. This conditional guard
    // requires scalar text on the original context only when a value is supplied,
    // like existing route text guards, without narrowing unrelated events.
    let text_identity = match reference.field_type(&rule.target_identity) {
        Some("keyword" | "constant_keyword") => true,
        Some(_) => false,
        None => plan.singleton_scalar(&rule.target_identity, true),
    };
    if !plan.singleton_scalar(&rule.target_path, false)
        || !text_identity
        || !plan.replacement_is_current_base_field(&rule.target_identity)
    {
        return Err(invalid(
            "guarded integer requires unconditional scalar target and independent text identity",
        ));
    }
    Ok(true)
}

pub(super) fn value<'a>(
    rule: &GuardedIntegerRule,
    source: RawNode<'a>,
    context: RawNode<'_>,
    required: bool,
) -> Result<Option<RawNode<'a>>, Refusal> {
    let Some(value) = source.get(&rule.source_field) else {
        return if required {
            Err(Refusal::SourceValue)
        } else {
            Ok(None)
        };
    };
    let activity = source
        .get("activity_id")
        .and_then(|n| n.number())
        .and_then(|n| n.as_u64());
    if !activity.is_some_and(|id| rule.source_activities.contains(&id))
        || value.number().and_then(|n| n.as_i64()).is_none()
    {
        return Err(Refusal::SourceValue);
    }
    let mut owner = source;
    for part in &rule.source_owner {
        owner = owner
            .get(part)
            .filter(|n| n.kind() == Kind::Object)
            .ok_or(Refusal::SourceValue)?;
    }
    let identity = owner
        .get(&rule.source_identity)
        .and_then(|n| n.string())
        .filter(|v| !v.trim().is_empty())
        .ok_or(Refusal::SourceValue)?;
    let observed = observe(
        context,
        &rule.target_identity.split('.').collect::<Vec<_>>(),
    );
    if observed.observation.state != ObservationState::Present
        || observed
            .node
            .and_then(|n| n.string())
            .filter(|v| !v.trim().is_empty())
            != Some(identity)
    {
        return Err(Refusal::Association);
    }
    Ok(Some(value))
}
