//! Custom ownership and native-fact protection driven by the packaged Nickel policy.
use super::{Compatibility, Finding};
use crate::model::definitions::ObjectDef;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CustomPolicy {
    scopes: BTreeMap<String, Scope>,
    nested_scopes: BTreeSet<String>,
    #[serde(default)]
    reported_trees: BTreeMap<String, ReportedTree>,
    entity_roots: BTreeMap<String, String>,
    role_roots: BTreeMap<String, BTreeMap<String, String>>,
    exact: BTreeMap<String, Exact>,
    reserved: BTreeMap<String, Reserved>,
    root_nested: BTreeMap<String, Nested>,
    entity_copy_scopes: BTreeMap<String, Vec<String>>,
    scope_copy_scopes: BTreeMap<String, Vec<String>>,
    container_guard_roots: BTreeSet<String>,
    container_guard_entities: BTreeSet<String>,
    container_guard_objects: BTreeSet<String>,
    canonical_extensions: BTreeSet<String>,
    raw_copy_routes: Vec<RawRoute>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReportedTree {
    owner: String,
    native_root: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scope {
    role: String,
    #[serde(default)]
    entity: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Exact {
    entity: String,
    root: String,
    leaf: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reserved {
    parent: String,
    parent_entity: String,
    entity: String,
    prefix: String,
    always: bool,
    native_scopes: Vec<String>,
    #[serde(default)]
    leaves: BTreeSet<String>,
    #[serde(default)]
    guard_before_binding: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nested {
    root: String,
    #[serde(default)]
    children: BTreeMap<String, String>,
    #[serde(default)]
    only_reserved: bool,
    #[serde(default)]
    only_children: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRoute {
    prefix: String,
    root: String,
    #[serde(default)]
    strip_components: BTreeSet<String>,
}
struct Binding<'a> {
    role: &'a str,
    entity: &'a str,
    leaf: &'a str,
    root: &'a str,
}
fn reported_tree_binding<'a>(
    policy: &'a CustomPolicy,
    object: &ObjectDef,
    path: &'a str,
) -> Option<Binding<'a>> {
    let (prefix, tree) =
        std::iter::successors(path.rsplit_once('.'), |(parent, _)| parent.rsplit_once('.'))
            .find_map(|(prefix, _)| policy.reported_trees.get(prefix).map(|tree| (prefix, tree)))?;
    let (_, entity) = prefix.rsplit_once('.')?;
    let leaf = path.strip_prefix(prefix)?.strip_prefix('.')?;
    (tree.owner == object.name).then_some(Binding {
        role: "target",
        entity,
        leaf,
        root: &tree.native_root,
    })
}
fn metadata(object: &ObjectDef) -> bool {
    object.roles == ["target"]
        && !object.state_graph
        && object.ecs_fields.is_empty()
        && object.identity_fields.is_empty()
}
fn parent<'a>(objects: &[&'a ObjectDef], name: &str) -> Option<&'a ObjectDef> {
    let mut candidates = objects.iter().copied().filter(|o| o.name == name);
    let candidate = candidates.next()?;
    candidates.next().is_none().then_some(candidate)
}
fn reserved_valid(name: &str, rule: &Reserved, object: &ObjectDef, objects: &[&ObjectDef]) -> bool {
    if object.name != name
        || object.instantiated_as != rule.entity
        || object.within != [rule.parent.as_str()]
        || !metadata(object)
    {
        return false;
    }
    let Some(owner) = parent(objects, &rule.parent) else {
        return false;
    };
    let prefix = format!("ecspect.target.{}.", rule.parent_entity);
    owner.instantiated_as == rule.parent_entity
        && owner.within.is_empty()
        && metadata(owner)
        && owner.fields.iter().any(|f| {
            f.path
                .strip_prefix(&prefix)
                .is_some_and(|leaf| !leaf.is_empty() && !leaf.contains('.'))
        })
}
impl Compatibility {
    fn custom_binding<'a>(
        &'a self,
        object: &'a ObjectDef,
        objects: &[&ObjectDef],
        path: &'a str,
    ) -> Option<Binding<'a>> {
        let policy = &self.policy.custom;
        let reserved = policy
            .reserved
            .iter()
            .find(|(name, r)| (r.always && *name == &object.name) || path.starts_with(&r.prefix));
        if !object.within.is_empty() || reserved.is_some() {
            if let Some((name, rule)) = reserved {
                if !reserved_valid(name, rule, object, objects) {
                    return None;
                }
                let leaf = path.strip_prefix(&rule.prefix)?;
                if leaf.is_empty()
                    || leaf.contains('.')
                    || (!rule.leaves.is_empty() && !rule.leaves.contains(leaf))
                {
                    return None;
                }
                if rule.guard_before_binding {
                    return Some(Binding {
                        role: "target",
                        entity: &object.instantiated_as,
                        leaf,
                        root: rule.native_scopes.first()?,
                    });
                }
            }
            let (scope, suffix) = path.split_once(".ecspect.").or_else(|| {
                path.strip_prefix("ecspect.target.")
                    .map(|suffix| ("ecspect.target", suffix))
            })?;
            let parts: Vec<_> = suffix.split('.').collect();
            if parts.len() != object.within.len() + 2 {
                return None;
            }
            let root = if scope == "ecspect.target" {
                let rule = policy.root_nested.get(*parts.first()?)?;
                if rule.only_reserved && reserved.is_none() {
                    return None;
                }
                if rule.only_children
                    && !parts
                        .get(1)
                        .is_some_and(|child| rule.children.contains_key(*child))
                {
                    return None;
                }
                parts
                    .get(1)
                    .and_then(|child| rule.children.get(*child))
                    .unwrap_or(&rule.root)
                    .as_str()
            } else {
                if !policy.nested_scopes.contains(scope) {
                    return None;
                }
                scope
            };
            let mut prefix = if scope == "ecspect.target" {
                scope.to_owned()
            } else {
                format!("{scope}.ecspect")
            };
            for (index, name) in object.within.iter().enumerate() {
                let owner = parent(objects, name)?;
                let component = *parts.get(index)?;
                if owner.within != object.within[..index] || owner.instantiated_as != component {
                    return None;
                }
                prefix.push('.');
                prefix.push_str(component);
                let child_prefix = format!("{prefix}.");
                if !owner
                    .fields
                    .iter()
                    .any(|f| f.path.starts_with(&child_prefix))
                {
                    return None;
                }
            }
            return Some(Binding {
                role: "target",
                entity: parts.get(object.within.len())?,
                leaf: parts.get(object.within.len() + 1)?,
                root,
            });
        }
        if metadata(object)
            && let Some(binding) = reported_tree_binding(policy, object, path)
        {
            return Some(binding);
        }
        if let Some(exact) = policy.exact.get(path) {
            return metadata(object).then_some(Binding {
                role: "target",
                entity: &exact.entity,
                leaf: &exact.leaf,
                root: &exact.root,
            });
        }
        if let Some(leaf) = path.strip_prefix("ecspect.normalization.unmapped.") {
            return (object.roles == ["target"] && !leaf.contains('.')).then_some(Binding {
                role: "target",
                entity: "unmapped",
                leaf,
                root: "normalization.unmapped",
            });
        }
        if let Some(suffix) = path.strip_prefix("ecspect.") {
            let (role, suffix) = suffix.split_once('.')?;
            let (entity, leaf) = suffix.split_once('.')?;
            if leaf.contains('.') {
                return None;
            }
            let root = policy
                .entity_roots
                .get(entity)
                .or_else(|| policy.role_roots.get(role).and_then(|r| r.get(entity)))
                .map_or(entity, String::as_str);
            return Some(Binding {
                role,
                entity,
                leaf,
                root,
            });
        }
        let (scope, suffix) = path.split_once(".ecspect.")?;
        let rule = policy.scopes.get(scope)?;
        let (entity, leaf) = suffix.split_once('.')?;
        (object.roles == [rule.role.as_str()]
            && !leaf.contains('.')
            && rule
                .entity
                .as_deref()
                .is_none_or(|expected| entity == expected))
        .then_some(Binding {
            role: &rule.role,
            entity,
            leaf,
            root: scope,
        })
    }
    fn native_concept(&self, path: &str, containers: bool, canonical: bool) -> bool {
        self.reference.field_type(path).is_some()
            || (containers && self.container(path))
            || (canonical && self.policy.custom.canonical_extensions.contains(path))
    }
    fn copies_native(&self, object: &ObjectDef, path: &str, binding: &Binding<'_>) -> bool {
        let policy = &self.policy.custom;
        let native = format!("{}.{}", binding.root, binding.leaf);
        let containers = !path.starts_with("ecspect.")
            || policy.container_guard_roots.contains(binding.root)
            || policy
                .container_guard_entities
                .contains(&object.instantiated_as)
            || policy.container_guard_objects.contains(&object.name);
        if self.native_concept(&native, containers, false)
            || (native != path && policy.canonical_extensions.contains(&native))
        {
            return true;
        }
        if policy
            .entity_copy_scopes
            .get(&object.instantiated_as)
            .into_iter()
            .chain(policy.scope_copy_scopes.get(binding.root))
            .flatten()
            .any(|scope| self.native_concept(&format!("{scope}.{}", binding.leaf), true, false))
        {
            return true;
        }
        if policy
            .reserved
            .values()
            .filter(|r| path.starts_with(&r.prefix))
            .any(|r| {
                r.native_scopes.iter().any(|scope| {
                    self.native_concept(&format!("{scope}.{}", binding.leaf), true, true)
                })
            })
        {
            return true;
        }
        if let Some(route) = policy
            .raw_copy_routes
            .iter()
            .filter(|r| path.starts_with(&r.prefix))
            .max_by_key(|r| r.prefix.len())
            && let Some(suffix) = path.strip_prefix(&route.prefix)
        {
            let suffix = suffix
                .split_once('.')
                .filter(|(component, _)| route.strip_components.contains(*component))
                .map_or(suffix, |(_, rest)| rest);
            if self.native_concept(&format!("{}.{suffix}", route.root), true, true) {
                return true;
            }
        }
        false
    }
    pub(super) fn custom_object(&self, object: &ObjectDef, objects: &[&ObjectDef]) -> Vec<Finding> {
        let policy = &self.policy.custom;
        let mut findings = Vec::new();
        if let Some(rule) = policy.reserved.get(&object.name).filter(|r| r.always)
            && !reserved_valid(&object.name, rule, object, objects)
        {
            findings.push(Finding::error("I5", &object.name, "reserved metadata identity requires its exact declared parent and metadata-only shape"));
        }
        for field in &object.fields {
            // The explicit reuse checker proves this exact owner and ECS suffix.
            // Malformed declarations still undergo ordinary custom checks.
            if matches!(self.explicit_reuse(object, field), Ok(true)) {
                continue;
            }
            // A closed leaf allowlist must not suppress evidence of a native copy.
            let independent_copy = policy
                .reserved
                .get(&object.name)
                .filter(|r| r.guard_before_binding)
                .is_some_and(|r| {
                    field.path.strip_prefix(&r.prefix).is_some_and(|leaf| {
                        r.native_scopes.iter().any(|scope| {
                            self.native_concept(&format!("{scope}.{leaf}"), true, false)
                        })
                    })
                });
            let binding = self.custom_binding(object, objects, &field.path);
            if independent_copy
                || binding
                    .as_ref()
                    .is_some_and(|b| self.copies_native(object, &field.path, b))
            {
                findings.push(Finding::error(
                    "I2",
                    &field.path,
                    "native ECS concept redeclared under a custom field",
                ));
            }
            if !binding.is_some_and(|b| {
                object.roles.iter().any(|r| r == b.role) && object.instantiated_as == b.entity
            }) {
                findings.push(Finding::error(
                    "I5",
                    &field.path,
                    "custom path does not bind the declared role, entity and scoped ancestor chain",
                ));
            }
        }
        findings
    }
}
