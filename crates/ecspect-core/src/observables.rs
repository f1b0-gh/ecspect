//! Native admission of bounded observable recipes. No event extraction occurs here.
use crate::{
    compatibility::Finding,
    ecs::EcsReference,
    model::{definitions::FieldDef, observables::*},
    validation::{ReferenceContext, ReferencePlan, SchemaCompiler},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
mod associations;
mod budget;
pub mod extract;
mod registry;
mod selectors;
mod storage_types;
pub use registry::{BoundReport, Registry, RegistryError};
pub use storage_types::ProjectionType;
const CATALOGUE_ID: &str = "observables";
type Selectors = BTreeMap<String, BTreeMap<String, ValueSelector>>;
fn err(code: &str, subject: impl Into<String>, message: impl Into<String>) -> Finding {
    Finding::error(code, subject, message)
}

/// One compiler borrows the already admitted native/custom field context.
pub struct Compiler<'a> {
    schema: &'a SchemaCompiler,
    contexts: BTreeMap<String, ReferenceContext>,
}
/// Constructible only after complete recipe admission, never from an unchecked map.
pub struct Plan {
    definitions: BTreeMap<String, ResolvedObservable>,
    references: BTreeMap<String, ReferencePlan>,
    storage_types: BTreeMap<String, String>,
}
#[derive(Debug, Serialize)]
pub struct ResolvedObservable {
    field_owners: BTreeMap<String, String>,
    associations: Vec<Association>,
    role: Option<String>,
    value_type: Option<ValueType>,
    selectors: Selectors,
    description: String,
}
impl Plan {
    pub fn reference(&self, schema: &str, binding: &str, target: &str) -> Option<&ReferencePlan> {
        self.references.get(&format!("{schema}#{binding}#{target}"))
    }
    pub fn get(&self, name: &str) -> Option<&ResolvedObservable> {
        self.definitions.get(name)
    }
    pub fn definitions(&self) -> &BTreeMap<String, ResolvedObservable> {
        &self.definitions
    }
    pub fn len(&self) -> usize {
        self.definitions.len()
    }
    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }
}
impl ResolvedObservable {
    pub fn associations(&self) -> &[Association] {
        &self.associations
    }
    pub fn role(&self) -> Option<&str> {
        self.role.as_deref()
    }
    pub fn value_type(&self) -> Option<ValueType> {
        self.value_type
    }
    pub fn field_owners(&self) -> &BTreeMap<String, String> {
        &self.field_owners
    }
    pub fn selectors(&self) -> &Selectors {
        &self.selectors
    }
    pub fn description(&self) -> &str {
        &self.description
    }
}
pub(crate) struct NativeFields<'a> {
    pub(crate) native: &'a EcsReference,
    pub(crate) additive: &'a BTreeMap<String, FieldDef>,
}
impl NativeFields<'_> {
    fn kind(&self, path: &str) -> Option<&str> {
        // Elasticsearch multifields are not independently supplied event values.
        match (self.native.fields.get(path), self.additive.get(path)) {
            (Some(native), None) => Some(&native.kind),
            (None, Some(custom)) => Some(&custom.kind),
            _ => None,
        }
    }
    fn arrays(&self) -> BTreeSet<String> {
        self.native
            .fields
            .iter()
            .filter(|(_, f)| f.many && matches!(f.kind.as_str(), "object" | "nested"))
            .map(|(path, _)| path.clone())
            .chain(
                self.additive
                    .iter()
                    .filter(|(_, f)| f.kind == "nested")
                    .map(|(path, _)| path.clone()),
            )
            .collect()
    }
}
impl<'a> Compiler<'a> {
    pub fn new(schema: &'a SchemaCompiler) -> Self {
        Self {
            schema,
            contexts: BTreeMap::new(),
        }
    }
    /// Explicit event context; never locate a schema from a selector's string.
    pub fn add_reference_context(
        &mut self,
        id: &str,
        event: crate::model::definitions::EventSchema,
    ) -> Result<(), crate::Error> {
        if !selectors::schema_id(id)
            || id != format!("events/{}/{}", event.domain, event.class)
            || self.contexts.contains_key(id)
            || self.contexts.len() >= 64
        {
            return Err(crate::Error::Invalid(
                "unique matching native event ID required; at most 64 contexts".into(),
            ));
        }
        let context = self.schema.observable_context(event)?;
        self.contexts.insert(id.into(), context);
        Ok(())
    }
    /// Refuse all output on any invalid recipe, missing reference context or limit.
    pub fn compile(&self, source: &ObservableCatalogue) -> Result<Plan, Vec<Finding>> {
        budget::declarations(source).map_err(|finding| vec![finding])?;
        let types = self.schema.observable_fields();
        let object_arrays = types.arrays();
        let mut output_budget = budget::Budget::default();
        let mut findings = Vec::new();
        if source.format_version != 1 || source.observables.is_empty() {
            findings.push(err(
                "OBS1",
                CATALOGUE_ID,
                "format_version 1 et définitions non vides requis",
            ));
        }
        let mut resolved = BTreeMap::new();
        let mut references = BTreeMap::new();
        for (name, definition) in &source.observables {
            if findings.len() >= 4096 {
                return Err(vec![budget::limit("too many declaration findings")]);
            }
            let subject = format!("{CATALOGUE_ID}#{name}");
            if !identifier(name) {
                findings.push(err("OBS1", &subject, "identifiant lower-kebab-case requis"));
            }
            if definition
                .role
                .as_ref()
                .is_some_and(|role| !identifier(role))
            {
                findings.push(err(
                    "OBS1",
                    &subject,
                    "rôle lower-kebab-case non vide requis",
                ));
            }
            if definition.associations.is_some() && definition.linked_fields.is_some() {
                findings.push(err(
                    "OBS1",
                    &subject,
                    "associations et linked_fields sont exclusifs",
                ));
            }
            if definition.required_observables.is_empty() {
                if definition.fields.is_empty()
                    || definition.value_type.is_none()
                    || definition.algorithm.is_some()
                    || definition.linked_fields.is_some()
                    || definition.associations.is_some()
                    || !definition.optional_observables.is_empty()
                {
                    findings.push(err(
                        "OBS1",
                        &subject,
                        "primitive : fields non vide et value_type seuls requis",
                    ));
                    continue;
                }
                let mut paths = BTreeSet::new();
                let mut rows = Vec::new();
                let mut owners = BTreeMap::new();
                let mut selectors = BTreeMap::new();
                for field in &definition.fields {
                    if findings.len() >= 4096 {
                        return Err(vec![budget::limit("too many declaration findings")]);
                    }
                    let location = format!("{subject}.{}", field.path);
                    let certificate_hash = field.path.starts_with("tls.client.hash.")
                        || field.path.starts_with("tls.server.hash.");
                    if (name == "hash" && certificate_hash)
                        || (name == "x509-fingerprint" && !certificate_hash)
                    {
                        findings.push(err(
                            "OBS5",
                            &location,
                            "séparer les hashes de contenu des empreintes de certificats TLS",
                        ));
                    }
                    let kind = types.kind(&field.path);
                    if !paths.insert(&field.path) {
                        findings.push(err(
                            "OBS2",
                            &location,
                            "champ unique avec une seule autorité requis",
                        ));
                    }
                    let compatible_type = match &field.selector {
                        None => {
                            !selectors::is_reference_path(&field.path)
                                && compatible(definition.value_type, kind)
                        }
                        Some(
                            selector @ ValueSelector::Reference {
                                schema,
                                binding,
                                target,
                            },
                        ) => {
                            let kind = if types.kind(target) == Some("long") {
                                crate::model::relations::ValueType::Number
                            } else {
                                crate::model::relations::ValueType::String
                            };
                            let selected = self
                                .contexts
                                .get(schema)
                                .ok_or_else(|| {
                                    crate::Error::Invalid(
                                        "explicit admitted native reference context required"
                                            .into(),
                                    )
                                })
                                .and_then(|context| {
                                    context.select(binding, &field.path, target, kind)
                                });
                            match selected {
                                Ok(plan) => {
                                    references.insert(format!("{schema}#{binding}#{target}"), plan);
                                }
                                Err(error) => {
                                    findings.push(err("OBS6", &location, error.to_string()))
                                }
                            }
                            selector.valid()
                                && !selectors::is_reference_path(target)
                                && definition.value_type != Some(ValueType::GeoPoint)
                                && compatible(Some(ValueType::String), types.kind(&field.path))
                                && compatible(definition.value_type, types.kind(target))
                        }
                        Some(selector) => {
                            !selectors::is_reference_path(&field.path)
                                && selector.valid()
                                && compatible(Some(ValueType::String), kind)
                                && definition.value_type == selector.output_type()
                        }
                    };
                    if !compatible_type {
                        findings.push(err(
                            "OBS2",
                            &location,
                            "champ déclaré de type compatible requis",
                        ));
                    }
                    let prefix = format!("{}.", field.owner);
                    let exact_endpoint =
                        matches!(definition.value_type, Some(ValueType::Ip | ValueType::Port))
                            || name == "domain";
                    let exact_endpoint = exact_endpoint || field.selector.is_some();
                    if !dotted(&field.owner)
                        || !field.path.starts_with(&prefix)
                        || field.path == prefix
                        || !preserves_array_owner(field, &object_arrays)
                        || (exact_endpoint
                            && field.path.rsplit_once('.').map(|(p, _)| p)
                                != Some(field.owner.as_str()))
                    {
                        findings.push(err(
                            "OBS2",
                            &location,
                            "propriétaire exact requis ; conserver le périmètre NAT",
                        ));
                    }
                    rows.push(BTreeMap::from([(name.clone(), field.path.clone())]));
                    owners.insert(field.path.clone(), field.owner.clone());
                    if let Some(selector) = &field.selector {
                        selectors.insert(field.path.clone(), selector.clone());
                    }
                }
                let value = ResolvedObservable {
                    associations: rows.into_iter().map(Association::from_fields).collect(),
                    field_owners: owners,
                    role: definition.role.clone(),
                    value_type: definition.value_type,
                    selectors: if selectors.is_empty() {
                        BTreeMap::new()
                    } else {
                        BTreeMap::from([(name.clone(), selectors)])
                    },
                    description: definition.description.clone(),
                };
                for row in &value.associations {
                    output_budget.row(row).map_err(|f| vec![f])?;
                }
                output_budget.metadata(name, &value).map_err(|f| vec![f])?;
                resolved.insert(name.clone(), value);
            } else {
                if !definition.fields.is_empty() || definition.value_type.is_some() {
                    findings.push(err("OBS1", &subject, "une composition référence ses composants sans redéclarer leurs champs/types"));
                }
                let mut seen = BTreeSet::new();
                for required in definition
                    .required_observables
                    .iter()
                    .chain(&definition.optional_observables)
                {
                    if findings.len() >= 4096 {
                        return Err(vec![budget::limit("too many declaration findings")]);
                    }
                    if !seen.insert(required) || !source.observables.contains_key(required) {
                        findings.push(err(
                            "OBS3",
                            &subject,
                            format!("prérequis inconnu ou dupliqué : {required}"),
                        ));
                    }
                }
            }
        }
        if !findings.is_empty() {
            return Err(findings);
        }

        // Iterative dependency resolution avoids recursive stack growth. It never
        // expands products: every multi-component row must already be declared.
        let mut depths: BTreeMap<String, usize> = resolved.keys().map(|n| (n.clone(), 1)).collect();
        let mut pending: BTreeSet<_> = source
            .observables
            .keys()
            .filter(|n| !resolved.contains_key(*n))
            .collect();
        while !pending.is_empty() {
            let ready: Vec<_> = pending
                .iter()
                .copied()
                .filter(|name| {
                    source.observables.get(*name).is_some_and(|d| {
                        d.required_observables
                            .iter()
                            .chain(&d.optional_observables)
                            .all(|r| resolved.contains_key(r))
                    })
                })
                .collect();
            if ready.is_empty() {
                for name in pending {
                    findings.push(err(
                        "OBS3",
                        format!("{CATALOGUE_ID}#{name}"),
                        "cycle de composition ou dépendance bloquée par un cycle",
                    ));
                }
                break;
            }
            for name in ready {
                pending.remove(name);
                let Some(definition) = source.observables.get(name) else {
                    continue;
                };
                let depth = 1 + definition
                    .required_observables
                    .iter()
                    .chain(&definition.optional_observables)
                    .filter_map(|n| depths.get(n))
                    .copied()
                    .max()
                    .unwrap_or(0);
                if depth > 64 {
                    return Err(vec![budget::limit("dependency depth exceeds 64")]);
                }
                depths.insert(name.clone(), depth);
                match associations::compose(
                    name,
                    definition,
                    &resolved,
                    &types,
                    &object_arrays,
                    &mut output_budget,
                ) {
                    Ok(value) => {
                        output_budget.metadata(name, &value).map_err(|f| vec![f])?;
                        resolved.insert(name.clone(), value);
                    }
                    Err(finding) => findings.push(finding),
                }
            }
            if !findings.is_empty() {
                break;
            }
        }
        if findings.is_empty() {
            let storage_types = storage_types::collect(&resolved, &types, &mut output_budget)
                .map_err(|finding| vec![finding])?;
            Ok(Plan {
                definitions: resolved,
                references,
                storage_types,
            })
        } else {
            Err(findings)
        }
    }
}

fn identifier(value: &str) -> bool {
    value.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    }) && value.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
}

fn dotted(value: &str) -> bool {
    value.len() <= 4096
        && value.split('.').count() <= 64
        && value.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        })
}

fn preserves_array_owner(field: &ObservableField, arrays: &BTreeSet<String>) -> bool {
    arrays.iter().all(|array| {
        !field.path.starts_with(&format!("{array}."))
            || field.owner == *array
            || field.owner.starts_with(&format!("{array}."))
    })
}

fn compatible(value: Option<ValueType>, kind: Option<&str>) -> bool {
    match value {
        Some(ValueType::Ip) => kind == Some("ip"),
        Some(ValueType::Port) => kind == Some("long"),
        Some(ValueType::Integer) => kind == Some("long"),
        Some(ValueType::Cidr) => compatible(Some(ValueType::String), kind),
        Some(ValueType::GeoPoint) => kind == Some("geo_point"),
        Some(ValueType::String) => matches!(
            kind,
            Some("keyword" | "wildcard" | "match_only_text" | "text" | "constant_keyword")
        ),
        None => false,
    }
}
