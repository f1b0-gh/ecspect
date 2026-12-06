//! Closed ECS-derived placements: exact source, suffix, owner and leaf contract.
use super::Compatibility;
use crate::model::definitions::{FieldDef, ObjectDef};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Placement {
    #[serde(default)]
    exact: bool,
    source: String,
    entity: String,
    role: String,
}

fn suffix<'a>(path: &'a str, prefix: &str) -> Option<&'a str> {
    path.strip_prefix(prefix)?
        .strip_prefix('.')
        .filter(|s| !s.is_empty())
}

impl Compatibility {
    /// False means an ordinary extension, true an admitted reuse declaration.
    /// Reserved target branches cannot silently fall back to ordinary extensions.
    pub(crate) fn explicit_reuse(
        &self,
        object: &ObjectDef,
        field: &FieldDef,
    ) -> Result<bool, &'static str> {
        let placement = self.policy.ecs_reuse.iter().find(|(target, rule)| {
            field.path == **target || (!rule.exact && suffix(&field.path, target).is_some())
        });
        if placement.is_none() && field.ecs_reuse.is_none() {
            return Ok(false);
        }
        let (target, rule) =
            placement.ok_or("ECS reuse outside an authorized extension placement")?;
        let source = field
            .ecs_reuse
            .as_deref()
            .ok_or("reserved ECS-derived extension requires ecs_reuse provenance")?;
        // A leaf placement admits exactly one native field. Existing branch
        // placements still require the same nonempty source/target suffix.
        if field.path != *target || source != rule.source {
            if rule.exact {
                return Err("ECS reuse must match the exact authorized source and target");
            }
            let source_suffix = suffix(source, &rule.source)
                .ok_or("ECS reuse source outside the authorized branch")?;
            if suffix(&field.path, target) != Some(source_suffix) {
                return Err("ECS reuse must preserve the exact source suffix");
            }
        }
        let native = self.reference.fields.get(source).ok_or("ECS reuse requires an exact native event field, not a multifield or implicit container")?;
        if !self.policy.object_leaf_types.contains(&native.kind)
            || field.kind != native.kind
            || field.allowed_values != native.values
            || field.substring_searchable != (native.kind == "wildcard")
        {
            return Err("ECS-derived extension must preserve the native leaf type and vocabulary");
        }
        if object.instantiated_as != rule.entity
            || object.roles != [rule.role.as_str()]
            || !object.within.is_empty()
            || object.state_graph
            || !object.ecs_fields.is_empty()
            || !object.identity_fields.is_empty()
        {
            return Err("ECS reuse requires the authorized metadata-only owner and role");
        }
        Ok(true)
    }
}
