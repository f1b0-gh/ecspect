//! Static ECS compatibility, separate from complete schema and event admission.
//! Policy tables come only from the packaged Nickel source, never from candidates.
mod custom;
mod ownership;
mod reuse;
use crate::{
    Error,
    ecs::EcsReference,
    evaluate, evaluate_expression,
    model::{
        Definition,
        definitions::{EventSchema, ObjectDef},
    },
};
pub use ownership::{ObjectContext, check_ownership};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
const POLICY: &str = include_str!("../reference/compatibility-policy.ncl");
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub definition: Option<String>,
    pub code: String,
    pub subject: String,
    pub message: String,
}
impl Finding {
    pub fn error(code: &str, subject: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            definition: None,
            code: code.into(),
            subject: subject.into(),
            message: message.into(),
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    format_version: u32,
    ecs_version: String,
    extension_namespaces: BTreeSet<String>,
    additional_object_containers: BTreeSet<String>,
    object_or_nested_containers: BTreeSet<String>,
    exact_extensions: BTreeMap<String, String>,
    extension_types: BTreeSet<String>,
    object_leaf_types: BTreeSet<String>,
    domains: BTreeSet<String>,
    roles: BTreeSet<String>,
    native_roles: BTreeMap<String, BTreeMap<String, NativeRole>>,
    ecs_reuse: BTreeMap<String, reuse::Placement>,
    custom: custom::CustomPolicy,
}
impl Policy {
    fn load(ecs_version: &str) -> Result<Self, Error> {
        let policy: Self = serde_json::from_value(evaluate_expression(POLICY)?)?;
        if policy.format_version != 1 || policy.ecs_version != ecs_version {
            return Err(Error::Invalid(
                "unsupported compatibility policy version".into(),
            ));
        }
        Ok(policy)
    }
}

/// Dataset commitments use object roles, not the SemanticNeed vocabulary.
pub(crate) fn declared_roles(ecs_version: &str) -> Result<BTreeSet<String>, Error> {
    Ok(Policy::load(ecs_version)?.roles)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeRole {
    #[serde(default)]
    fields: BTreeSet<String>,
    #[serde(default)]
    prefixes: Vec<String>,
    #[serde(default)]
    excluded_prefixes: Vec<String>,
}
impl NativeRole {
    fn permits(&self, path: &str) -> bool {
        (self.fields.contains(path) || self.prefixes.iter().any(|p| path.starts_with(p)))
            && !self.excluded_prefixes.iter().any(|p| path.starts_with(p))
    }
}
pub struct Compatibility {
    reference: EcsReference,
    policy: Policy,
}
fn snake(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}
impl Compatibility {
    pub(crate) fn domain_supported(&self, domain: &str) -> bool {
        self.policy.domains.contains(domain)
    }
    pub(crate) fn into_reference(self) -> EcsReference {
        self.reference
    }
    /// Global custom field and ownership checks over typed object definitions.
    pub fn check_objects(&self, objects: &BTreeMap<String, ObjectDef>) -> Vec<Finding> {
        let values: Vec<_> = objects.values().collect();
        let contexts = objects
            .iter()
            .map(|(id, o)| (id.clone(), ObjectContext::from(o)))
            .collect();
        let mut out = check_ownership(&contexts);
        let mut names = BTreeMap::new();
        let mut fields = BTreeMap::new();
        let mut types = BTreeMap::new();
        for (id, object) in objects {
            let mut local = self.object(object);
            local.extend(self.custom_object(object, &values));
            if let Some(previous) = names.insert(&object.name, id) {
                local.push(Finding::error(
                    "O1",
                    &object.name,
                    format!("name also declared by {previous}"),
                ));
            }
            for field in &object.fields {
                if let Some(previous) = fields.insert(field.path.clone(), id.clone()) {
                    local.push(Finding::error(
                        "O1",
                        &field.path,
                        format!("field also declared by {previous}"),
                    ));
                }
                types.insert(field.path.clone(), field.kind.clone());
            }
            for finding in &mut local {
                finding.definition = Some(id.clone());
            }
            out.extend(local);
        }
        if !types.is_empty() {
            for mut finding in self.check_types(&types) {
                finding.definition = fields.get(&finding.subject).cloned();
                out.push(finding);
            }
        }
        out.sort();
        out.dedup();
        out
    }
    pub fn load() -> Result<Self, Error> {
        let reference = EcsReference::load()?;
        let policy = Policy::load(reference.version())?;
        Ok(Self { reference, policy })
    }
    /// A caller-supplied tree cannot relax the policy compiled into this SDK.
    pub fn check_root(root: &Path) -> Result<(), Error> {
        EcsReference::check_root(root)?;
        if evaluate(&root.join("reference/compatibility-policy.ncl"), None)?
            != evaluate_expression(POLICY)?
        {
            return Err(Error::Invalid(
                "root compatibility policy differs from compiled SDK".into(),
            ));
        }
        Ok(())
    }
    fn container(&self, path: &str) -> bool {
        let prefix = format!("{path}.");
        self.reference
            .fields
            .range(prefix.clone()..)
            .next()
            .is_some_and(|(key, _)| key.starts_with(&prefix))
    }
    fn extension(&self, path: &str) -> bool {
        self.policy.exact_extensions.contains_key(path)
            || self.policy.extension_namespaces.iter().any(|prefix| {
                path.strip_prefix(prefix)
                    .is_some_and(|suffix| suffix.starts_with('.'))
            })
    }
    /// Static mapping declarations, including native multifields. Not event payloads.
    pub fn check_types(&self, types: &BTreeMap<String, String>) -> Vec<Finding> {
        let mut findings = Vec::new();
        if types.is_empty() {
            findings.push(Finding::error(
                "T1",
                "mapping",
                "at least one field is required",
            ));
        }
        for (path, kind) in types {
            if path.split('.').any(str::is_empty) {
                findings.push(Finding::error("I1", path, "empty path segment"));
                continue;
            }
            if let Some(expected) = self.reference.field_type(path) {
                if kind != expected {
                    findings.push(Finding::error(
                        "I2",
                        path,
                        format!(
                            "ECS {} requires {expected}, got {kind}",
                            self.reference.version()
                        ),
                    ));
                }
            } else if self.policy.object_or_nested_containers.contains(path) {
                if !matches!(kind.as_str(), "object" | "nested") {
                    findings.push(Finding::error(
                        "I2",
                        path,
                        "normalization container requires object or nested",
                    ));
                }
            } else if self.container(path)
                || self.policy.extension_namespaces.contains(path)
                || self.policy.additional_object_containers.contains(path)
            {
                if kind != "object" {
                    findings.push(Finding::error("I2", path, "container requires object"));
                }
            } else if let Some(expected) = self.policy.exact_extensions.get(path) {
                if kind != expected {
                    findings.push(Finding::error(
                        "T1",
                        path,
                        format!("pinned extension requires {expected}"),
                    ));
                }
            } else if self.extension(path) {
                if !self.policy.extension_types.contains(kind) {
                    findings.push(Finding::error(
                        "T1",
                        path,
                        format!("unsupported extension type: {kind}"),
                    ));
                }
            } else {
                let root = path.split_once('.').map_or(path.as_str(), |(root, _)| root);
                findings.push(Finding::error(
                    if self.reference.fields.contains_key(root) || self.container(root) {
                        "I2"
                    } else {
                        "I1"
                    },
                    path,
                    "field outside native ECS or approved extension namespaces",
                ));
            }
            for (offset, _) in path.match_indices('.') {
                let parent = &path[..offset];
                let multifield = path
                    .rsplit_once('.')
                    .is_some_and(|(prefix, _)| prefix == parent)
                    && !self.reference.fields.contains_key(path)
                    && self.reference.field_type(path).is_some();
                let scalar = types
                    .get(parent)
                    .map(String::as_str)
                    .into_iter()
                    .chain(self.reference.field_type(parent))
                    .any(|t| !matches!(t, "object" | "nested"));
                if scalar && !multifield {
                    findings.push(Finding::error(
                        "I2",
                        path,
                        format!("collision with scalar parent {parent}"),
                    ));
                    break;
                }
            }
        }
        findings
    }
    /// Class/object metadata and native entity/role reuse; other kinds fail closed.
    /// Custom path bindings, global ownership, FieldSchema and events are separate.
    pub fn check_definition(
        &self,
        id: &str,
        definition: &Definition,
    ) -> Result<Vec<Finding>, Error> {
        let mut findings = match definition {
            Definition::Event(event) => self.event(event),
            Definition::NativeObject(object) | Definition::ExtensionObject(object) => {
                self.object(object)
            }
            _ => {
                return Err(Error::Invalid(format!(
                    "static definition checks unsupported for {id}"
                )));
            }
        };
        for finding in &mut findings {
            finding.definition = Some(id.into());
        }
        Ok(findings)
    }
    pub(crate) fn event(&self, event: &EventSchema) -> Vec<Finding> {
        let mut out = Vec::new();
        if !snake(&event.class) || event.class.starts_with('_') {
            out.push(Finding::error(
                "V2",
                &event.class,
                "class name must be snake_case without leading underscore",
            ));
        }
        if !self.policy.domains.contains(&event.domain) {
            out.push(Finding::error(
                "D1",
                &event.class,
                "domain outside the pinned policy",
            ));
        }
        let categories = self
            .reference
            .fields
            .get("event.category")
            .map(|f| f.values.as_slice())
            .unwrap_or(&[]);
        match event.uncategorized_reason.as_deref() {
            Some(reason) => {
                if !event.compatible_event_category.is_empty()
                    || reason.trim().is_empty()
                    || reason.len() > 1024
                    || reason.chars().any(char::is_control)
                {
                    out.push(Finding::error(
                        "I4",
                        &event.class,
                        "uncategorized_reason requires no compatible category and nonblank text of at most 1024 bytes without control characters",
                    ));
                }
            }
            None if event.compatible_event_category.is_empty() => {
                out.push(Finding::error(
                    "I4",
                    &event.class,
                    "compatible event.category or explicit uncategorized_reason is required",
                ));
            }
            None => {}
        }
        for category in &event.compatible_event_category {
            if !categories.contains(category) {
                out.push(Finding::error(
                    "I4",
                    &event.class,
                    format!("unknown ECS event.category: {category}"),
                ));
            }
        }
        let mut activities = BTreeSet::new();
        for activity in &event.activities {
            let subject = format!("{}/{}", event.class, activity.name);
            if !activities.insert(&activity.name) {
                out.push(Finding::error("V1", &subject, "duplicate activity"));
            }
            if !snake(&activity.name) || activity.name.starts_with('_') {
                out.push(Finding::error(
                    "V2",
                    &subject,
                    "activity must be snake_case without leading underscore",
                ));
            }
        }
        out
    }
    fn object(&self, object: &ObjectDef) -> Vec<Finding> {
        let mut out = Vec::new();
        if !snake(&object.name) || !snake(&object.instantiated_as) {
            out.push(Finding::error(
                "O1",
                &object.name,
                "object and entity names must be snake_case",
            ));
        }
        if object.roles.is_empty()
            || object.roles.iter().collect::<BTreeSet<_>>().len() != object.roles.len()
            || object.roles.iter().any(|r| !self.policy.roles.contains(r))
            || object
                .ecs_fields
                .keys()
                .chain(object.identity_fields.keys())
                .any(|r| !object.roles.contains(r))
        {
            out.push(Finding::error(
                "I5",
                &object.name,
                "unique declared roles from the pinned policy required",
            ));
        }
        for (role, fields) in &object.ecs_fields {
            for path in fields {
                if !self.reference.fields.contains_key(path)
                    || !self
                        .policy
                        .native_roles
                        .get(&object.instantiated_as)
                        .and_then(|roles| roles.get(role))
                        .is_some_and(|rule| rule.permits(path))
                {
                    out.push(Finding::error(
                        "I2",
                        path,
                        format!("native field or ECS reuse invalid for {}/{} (multifields are not event fields)", object.instantiated_as, role),
                    ));
                }
            }
        }
        for role in &object.roles {
            if (object.state_graph || object.identity_fields.contains_key(role))
                && !object.identity_fields.get(role).is_some_and(|path| {
                    object
                        .ecs_fields
                        .get(role)
                        .is_some_and(|fields| fields.contains(path))
                        && self.reference.field_type(path) == Some("keyword")
                        && matches!(path.rsplit('.').next(), Some("id" | "entity_id" | "inode"))
                })
            {
                out.push(Finding::error(
                    "I6",
                    &object.name,
                    format!("role {role} requires a declared native keyword identity"),
                ));
            }
        }
        let mut types = BTreeMap::new();
        for field in &object.fields {
            if let Err(reason) = self.explicit_reuse(object, field) {
                out.push(Finding::error("I2", &field.path, reason));
            }
            if types
                .insert(field.path.clone(), field.kind.clone())
                .is_some()
            {
                out.push(Finding::error(
                    "O1",
                    &field.path,
                    "duplicate field declaration",
                ));
            }
            if !self.extension(&field.path) {
                out.push(Finding::error(
                    "I1",
                    &field.path,
                    "custom field outside an approved extension namespace",
                ));
            }
            if !field.path.split('.').all(snake) {
                out.push(Finding::error(
                    "I5",
                    &field.path,
                    "custom path segments must be snake_case",
                ));
            }
            if !self.policy.object_leaf_types.contains(&field.kind) {
                out.push(Finding::error(
                    "T1",
                    &field.path,
                    "unsupported object leaf type",
                ));
            }
            if field.substring_searchable && field.kind != "wildcard" {
                out.push(Finding::error(
                    "I7",
                    &field.path,
                    "substring search requires wildcard",
                ));
            }
            if !field.allowed_values.is_empty() && field.kind != "keyword" {
                out.push(Finding::error(
                    "T2",
                    &field.path,
                    "closed vocabulary requires keyword",
                ));
            }
        }
        if !types.is_empty() {
            out.extend(self.check_types(&types));
        }
        out
    }
}
