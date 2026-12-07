//! Additive ownership and native admission, separate from semantic equivalence.
use super::{MigrationKind, PackageSet, invalid};
use crate::{
    Error,
    catalogue::{Catalogue, Kind},
    ecs::EcsReference,
    evaluation::EvaluationSession,
    model::{
        Definition,
        definitions::{ObjectDef, ProfileDef},
    },
    validation::{SchemaCompiler, selection::admit_profile},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Ownership {
    definitions: BTreeMap<String, String>,
    objects: BTreeMap<String, String>,
    profiles: BTreeMap<String, String>,
    fields: BTreeMap<String, String>,
}
impl Ownership {
    pub(super) fn owns_field(&self, path: &str) -> bool {
        self.fields.contains_key(path)
    }
}
fn exact(declared: &[String], actual: impl Iterator<Item = String>) -> bool {
    declared.iter().cloned().collect::<BTreeSet<_>>() == actual.collect::<BTreeSet<_>>()
}
fn overlap(a: &str, b: &str) -> bool {
    a == b
        || a.strip_prefix(b).is_some_and(|s| s.starts_with('.'))
        || b.strip_prefix(a).is_some_and(|s| s.starts_with('.'))
}
fn version_key(version: &str) -> (&str, usize, &str) {
    let (day, rev) = version.split_once('.').unwrap_or((version, ""));
    (day, rev.len(), rev)
}

pub(super) fn check(
    catalogue: &Catalogue,
    set: &PackageSet,
    entries: &BTreeMap<String, String>,
) -> Result<Ownership, Error> {
    let mut objects = BTreeMap::<String, ObjectDef>::new();
    let mut object_owners = BTreeMap::new();
    let mut profile_owners = BTreeMap::new();
    let mut field_owners = BTreeMap::new();
    let mut all_fields = BTreeMap::new();
    let mut profile_domains = BTreeMap::<String, BTreeSet<String>>::new();
    let mut profiles = BTreeMap::<String, serde_json::Value>::new();
    let mut classes = BTreeMap::<String, Vec<String>>::new();
    let mut evaluator = EvaluationSession::default();
    for entry in catalogue.entries() {
        let owner = entries.get(&entry.id);
        match entry.kind {
            Kind::NativeObject | Kind::ExtensionObject => {
                let definition = catalogue.typed_definition(&entry.id)?;
                let object = match definition {
                    Definition::NativeObject(o) | Definition::ExtensionObject(o) => o,
                    _ => return Err(invalid("expected object")),
                };
                for field in &object.fields {
                    if let Some(previous) = all_fields.insert(field.path.clone(), entry.id.clone())
                    {
                        return Err(invalid(format!(
                            "field ownership collision: {} ({previous}, {})",
                            field.path, entry.id
                        )));
                    }
                    if let Some(owner) = owner {
                        field_owners.insert(field.path.clone(), owner.clone());
                    }
                }
                if let Some(owner) = owner {
                    object_owners.insert(object.name.clone(), owner.clone());
                }
                objects.insert(entry.id.clone(), object);
            }
            Kind::Profile => {
                let identity = catalogue.definition_identity(&entry.id, &mut evaluator)?;
                let domain = identity
                    .domain
                    .ok_or_else(|| invalid("profile domain missing"))?;
                let domains = profile_domains.entry(identity.name.clone()).or_default();
                // Base profiles select a domain. Package ownership declares an unqualified name.
                let owned_name = profile_owners.contains_key(&identity.name)
                    || (owner.is_some() && !domains.is_empty());
                if owned_name || !domains.insert(domain) {
                    return Err(invalid(format!(
                        "profile ownership collision: {}",
                        identity.name
                    )));
                }
                if let Some(owner) = owner {
                    profile_owners.insert(identity.name, owner.clone());
                    let value = catalogue.definition(&entry.id)?;
                    crate::validation::selection::source_hash(&value)?;
                    profiles.insert(entry.id.clone(), value);
                }
            }
            Kind::Event => {
                let identity = catalogue.definition_identity(&entry.id, &mut evaluator)?;
                classes.entry(identity.name).or_default().push(
                    identity
                        .domain
                        .ok_or_else(|| invalid("event domain missing"))?,
                );
            }
            _ => {}
        }
    }
    // Exact field ownership plus prefix collisions, including retained base fields.
    for field in field_owners.keys() {
        if all_fields
            .keys()
            .any(|other| other != field && overlap(field, other))
        {
            return Err(invalid(format!(
                "field ownership ancestor collision: {field}"
            )));
        }
    }
    for package in &set.packages {
        let id = &package.identity.id;
        let owned = |values: &BTreeMap<String, String>| {
            values
                .iter()
                .filter(|(_, owner)| *owner == id)
                .map(|(name, _)| name.clone())
                .collect::<Vec<_>>()
        };
        if !exact(
            &package.manifest.ownership.objects,
            owned(&object_owners).into_iter(),
        ) || !exact(
            &package.manifest.ownership.profiles,
            owned(&profile_owners).into_iter(),
        ) || !exact(
            &package.manifest.ownership.fields,
            owned(&field_owners).into_iter(),
        ) {
            return Err(invalid(format!(
                "package {id}: declared ownership differs from definitions"
            )));
        }
    }
    // Global compilation detects contradictions even in fields intentionally
    // unavailable to one package. Per-owner compilation then enforces visibility.
    let global = SchemaCompiler::new(objects.clone())?;
    let ecs = EcsReference::load()?;
    for package in &set.packages {
        let owner = &package.identity.id;
        let visible = objects
            .iter()
            .filter(|(id, _)| {
                entries
                    .get(*id)
                    .is_none_or(|other| set.allows_dependency(owner, other))
            })
            .map(|(id, o)| (id.clone(), o.clone()))
            .collect();
        let compiler = SchemaCompiler::new(visible)?;
        for (id, value) in &profiles {
            if entries.get(id) != Some(owner) {
                continue;
            }
            let profile: ProfileDef = serde_json::from_value(value.clone())?;
            if let Some(selected) = &profile.classes {
                for class in selected {
                    match classes.get(class).map(Vec::as_slice) {
                        Some([domain]) if *domain == profile.requirements.domain => {}
                        _ => {
                            return Err(invalid(format!(
                                "profile {id}: unknown, ambiguous or incompatible class {class}"
                            )));
                        }
                    }
                }
            }
            (|| {
                admit_profile(&global, profile)?;
                admit_profile(&compiler, serde_json::from_value(value.clone())?)
            })()
            .map_err(|source| Error::Definition {
                id: id.clone(),
                source: Box::new(source),
            })?;
        }
        for deprecation in &package.manifest.deprecations {
            let source = all_fields
                .get(&deprecation.field)
                .and_then(|id| objects.get(id))
                .and_then(|o| o.fields.iter().find(|f| f.path == deprecation.field))
                .ok_or_else(|| invalid("deprecated owned source field missing"))?;
            if !source.deprecated
                || version_key(&deprecation.since) > version_key(&set.plan.catalogue_version)
            {
                return Err(invalid(format!(
                    "inconsistent deprecation marker/version: {}",
                    deprecation.field
                )));
            }
            let (kind, many, values) =
                if let Some(native) = ecs.fields.get(&deprecation.replacement) {
                    (native.kind.as_str(), native.many, native.values.as_slice())
                } else {
                    let id = all_fields
                        .get(&deprecation.replacement)
                        .filter(|id| !entries.contains_key(*id))
                        .ok_or_else(|| {
                            invalid(format!(
                                "replacement is not a native base field: {}",
                                deprecation.replacement
                            ))
                        })?;
                    let native = objects
                        .get(id)
                        .and_then(|o| o.fields.iter().find(|f| f.path == deprecation.replacement))
                        .ok_or_else(|| invalid("native replacement missing"))?;
                    if native.deprecated {
                        return Err(invalid("replacement field is itself deprecated"));
                    }
                    (
                        native.kind.as_str(),
                        false,
                        native.allowed_values.as_slice(),
                    )
                };
            if kind != source.kind {
                return Err(invalid("replacement type is incompatible"));
            }
            if matches!(deprecation.migration.kind, MigrationKind::Identity)
                && (many
                    || (!values.is_empty()
                        && (source.allowed_values.is_empty()
                            || source.allowed_values.iter().any(|v| !values.contains(v)))))
            {
                return Err(invalid(
                    "identity replacement narrows cardinality or allowed values; explicit migration required",
                ));
            }
        }
    }
    Ok(Ownership {
        definitions: entries.clone(),
        objects: object_owners,
        profiles: profile_owners,
        fields: field_owners,
    })
}
