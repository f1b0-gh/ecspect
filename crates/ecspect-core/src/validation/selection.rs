//! Source-bound composition of native plans. Structural success is not producer proof.
mod prepared;
mod profile_classes;
#[cfg(test)]
mod reuse_tests;
#[cfg(test)]
mod source_budget_tests;
#[cfg(test)]
mod source_hash_feature_tests;
use super::{
    Diagnostic, EventPlan, RecordPlan, RequirementsPlan, SchemaCompiler, SchemaPlan, diagnostic,
    invalid, projection_domains::OwnerValueKind,
};
use crate::{
    Error,
    catalogue::{Catalogue, Entry, Kind},
    compilation::{CompilationPhase, CompilationProgress},
    evaluation::MAX_EVALUATED_SOURCE_NODES,
    model::{
        self, Definition,
        definitions::Requirements,
        fields::{Cardinality, FieldRule, FieldSchema, TaggedVariant},
    },
    packages::{self, Composition, PackageDeprecation},
    raw_document::RawDocument,
};
use serde::{
    Deserialize, Serialize, Serializer,
    ser::{SerializeMap, SerializeSeq},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    path::PathBuf,
    sync::Arc,
    time::Instant,
};

/// Explicit source IDs, not inferred classifications or dataset/release commitments.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Selection {
    Event {
        definition: String,
        activity: String,
        profiles: Vec<String>,
    },
    State {
        definition: String,
    },
    Record {
        definition: String,
    },
}
#[derive(Debug, Clone, Serialize)]
pub struct DefinitionSource {
    pub id: String,
    pub module: PathBuf,
    /// Identity of the exact evaluated declaration, including imported values.
    pub evaluated_sha256: String,
    /// When present, module is package-relative, not a local catalogue path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedded_authority: Option<EmbeddedAuthority>,
}
/// Independent reference compiled into the SDK, usable without catalogue I/O.
#[derive(Debug, Clone, Serialize)]
pub struct EmbeddedAuthority {
    pub package: String,
    pub package_version: String,
    pub reference_version: String,
    pub source_sha256: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SemanticStatus {
    NotEvaluated,
}
#[derive(Debug, Serialize)]
pub struct SourceDiagnostic<'a> {
    pub source: &'a DefinitionSource,
    pub diagnostic: Diagnostic,
}
#[derive(Debug, Serialize)]
#[must_use]
pub struct ValidationReport<'a> {
    pub diagnostics: Vec<SourceDiagnostic<'a>>,
    pub semantics: SemanticStatus,
    /// Nonblocking catalogue declarations; these do not assert event field usage.
    #[serde(skip_serializing_if = "<[PackageDeprecation]>::is_empty")]
    pub catalogue_advisories: &'a [PackageDeprecation],
}
impl ValidationReport<'_> {
    /// Selected structural constraints and native domains of present ECS fields.
    /// Unknown fields remain open; this does not certify semantics or publication.
    pub fn structure_valid(&self) -> bool {
        self.diagnostics.is_empty()
    }
}
struct Overlay {
    requirements: RequirementsPlan,
    fields: Option<SchemaPlan>,
}
enum Check {
    Event {
        plan: Arc<EventPlan>,
        activity: String,
    },
    Profile(Arc<Overlay>),
    State {
        overlay: Arc<Overlay>,
        kind: String,
    },
    Record(Box<RecordPlan>),
}
struct Component {
    source: usize,
    check: Check,
}
/// A selected composition with the native domains of all present known ECS fields.
///
/// The shared ECS guard is compiled from the SDK's pinned reference and its
/// authority appears in [`Self::sources`]. Absent ECS fields remain optional;
/// selection-specific requirements still apply. Unknown fields remain open.
/// Use [`crate::dataset::DatasetPlan`] for source identity and dataset constraints.
/// Successful validation does not prove semantics or confirm publication.
pub struct ValidationPlan {
    sources: Vec<Arc<DefinitionSource>>,
    components: Vec<Component>,
    ecs: Arc<super::ecs_event::Plan>,
    ecs_source: usize,
    composition: Option<Arc<Composition>>,
    ineligible_replacements: Arc<BTreeSet<String>>,
}

/// Ephemeral compiler and caches for one source epoch. The caller must check
/// its source epoch through the observer and before publishing any returned plan.
/// Independent calls must create a fresh context. This is not a public SDK cache.
pub(crate) struct SelectionPreparation<'a> {
    catalogue: &'a Catalogue,
    compiler: SchemaCompiler,
    ecs: Arc<super::ecs_event::Plan>,
    ecs_source: Arc<DefinitionSource>,
    objects: Vec<Arc<DefinitionSource>>,
    ineligible_replacements: Arc<BTreeSet<String>>,
    cache: prepared::Cache,
    composition: Option<Arc<Composition>>,
    selections: usize,
    failed: bool,
}

fn check_selection_count(
    selections: &[Selection],
    contexts: Option<&[(&str, &str)]>,
) -> Result<usize, Error> {
    let limit = if contexts.is_some() { 4096 } else { 64 };
    if selections.is_empty() || selections.len() > limit {
        return Err(invalid(
            "selection",
            &format!("between 1 and {limit} selections required"),
        ));
    }
    if contexts.is_some_and(|values| values.len() != selections.len()) {
        return Err(invalid("selection", "selection context count mismatch"));
    }
    Ok(limit)
}

impl<'a> SelectionPreparation<'a> {
    pub(crate) fn new(
        catalogue: &'a Catalogue,
        observer: &mut dyn FnMut(CompilationProgress) -> Result<(), Error>,
        event_names: Option<BTreeMap<String, Vec<String>>>,
        composition: Option<&Arc<Composition>>,
    ) -> Result<Self, Error> {
        let started = Instant::now();
        let mut object_sources = Vec::new();
        let mut objects = BTreeMap::new();
        for entry in catalogue
            .entries()
            .filter(|e| matches!(e.kind, Kind::NativeObject | Kind::ExtensionObject))
        {
            match load_entry(catalogue, entry, &mut object_sources).map_err(|source| {
                Error::Definition {
                    id: entry.id.clone(),
                    source: Box::new(source),
                }
            })? {
                Definition::NativeObject(o) | Definition::ExtensionObject(o) => {
                    objects.insert(entry.id.clone(), o);
                }
                _ => return Err(invalid(&entry.id, "expected object declaration")),
            }
        }
        let compiler = SchemaCompiler::new(objects)?;
        let ecs = Arc::new(super::ecs_event::Plan::compile(&compiler)?);
        let ecs_source = Arc::new(compiler.reference.embedded_definition_source()?);
        // Retain declaration eligibility once per batch; no catalogue I/O during
        // transition admission or event conversion, and no per-selection copy.
        let ineligible_replacements = Arc::new(
            compiler
                .extensions
                .iter()
                .filter(|(path, field)| {
                    field.deprecated || composition.is_some_and(|c| c.owns_field(path))
                })
                .map(|(path, _)| path.clone())
                .collect(),
        );
        observer(CompilationProgress {
            phase: CompilationPhase::Objects,
            elapsed: started.elapsed(),
            items: object_sources.len(),
        })?;
        Ok(Self {
            catalogue,
            compiler,
            ecs,
            ecs_source,
            objects: object_sources,
            ineligible_replacements,
            cache: prepared::Cache::new(event_names),
            composition: composition.map(Arc::clone),
            selections: 0,
            failed: false,
        })
    }

    /// Standalone audit contexts renew before their cumulative 64-route limit.
    pub(crate) fn can_fit(&self, count: usize) -> bool {
        !self.failed && count <= 64 && self.selections <= 64 - count
    }

    pub(crate) fn compile(
        &mut self,
        selections: &[Selection],
        observer: &mut dyn FnMut(CompilationProgress) -> Result<(), Error>,
        contexts: Option<&[(&str, &str)]>,
    ) -> Result<Vec<ValidationPlan>, Error> {
        let limit = check_selection_count(selections, contexts)?;
        if self.failed {
            return Err(invalid("selection", "failed preparation cannot be reused"));
        }
        if selections.len() > limit.saturating_sub(self.selections) {
            return Err(invalid(
                "selection",
                "preparation selection budget exhausted",
            ));
        }
        let started = Instant::now();
        // Refusals after preparation starts invalidate this context permanently.
        self.failed = true;
        let mut preparation =
            prepared::Preparation::new(self.catalogue, &self.compiler, &mut self.cache);
        let plans: Vec<_> = selections
            .iter()
            .enumerate()
            .map(|(index, selection)| {
                ValidationPlan::compile_with(
                    selection,
                    &mut preparation,
                    &self.objects,
                    &self.ineligible_replacements,
                    &self.ecs,
                    &self.ecs_source,
                )
                .map(|mut plan| {
                    plan.composition = self.composition.as_ref().map(Arc::clone);
                    plan
                })
                .map_err(|source| {
                    match contexts.and_then(|values| values.get(index)) {
                        Some((configuration, selection)) => Error::Selection {
                            configuration: (*configuration).into(),
                            selection: (*selection).into(),
                            source: Box::new(source),
                        },
                        None => source,
                    }
                })
            })
            .collect::<Result<_, _>>()?;
        observer(CompilationProgress {
            phase: CompilationPhase::Selections,
            elapsed: started.elapsed(),
            items: plans.len(),
        })?;
        self.selections += plans.len();
        self.failed = false;
        Ok(plans)
    }
}

/// Hash without retaining another serialized copy of an expanded definition.
struct SourceHash {
    hash: Sha256,
    bytes: usize,
}
impl Write for SourceHash {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > 16 * 1024 * 1024 - self.bytes {
            return Err(io::Error::other("selected source exceeds byte budget"));
        }
        self.hash.update(bytes);
        self.bytes += bytes.len();
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
/// Serialize object keys in lexical order regardless of serde_json features.
/// The preflight in source_hash bounds depth and nodes before this traversal.
/// Borrow values so large strings and numeric representations are not copied.
struct CanonicalSource<'a>(&'a Value);
impl Serialize for CanonicalSource<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Value::Object(fields) => {
                let mut entries: Vec<_> = fields.iter().collect();
                entries.sort_unstable_by_key(|(key, _)| *key);
                let mut map = serializer.serialize_map(Some(entries.len()))?;
                for (key, value) in entries {
                    map.serialize_entry(key, &CanonicalSource(value))?;
                }
                map.end()
            }
            Value::Array(values) => {
                let mut sequence = serializer.serialize_seq(Some(values.len()))?;
                for value in values {
                    sequence.serialize_element(&CanonicalSource(value))?;
                }
                sequence.end()
            }
            value => value.serialize(serializer),
        }
    }
}

pub(crate) fn source_hash(value: &Value) -> Result<String, Error> {
    let mut pending = vec![(value, 0)];
    let mut count = 0;
    while let Some((value, depth)) = pending.pop() {
        count += 1;
        if count > MAX_EVALUATED_SOURCE_NODES || depth > 64 {
            return Err(invalid("selection", "source node/depth budget exceeded"));
        }
        match value {
            Value::Array(values) => {
                if values.len() > MAX_EVALUATED_SOURCE_NODES {
                    return Err(invalid("selection", "source node budget exceeded"));
                }
                pending.extend(values.iter().map(|v| (v, depth + 1)));
            }
            Value::Object(values) => {
                if values.len() > MAX_EVALUATED_SOURCE_NODES
                    || values.keys().any(|k| k.len() > 4096)
                {
                    return Err(invalid("selection", "source key/node budget exceeded"));
                }
                pending.extend(values.values().map(|v| (v, depth + 1)));
            }
            _ => {}
        }
    }
    let mut writer = SourceHash {
        hash: Sha256::new(),
        bytes: 0,
    };
    serde_json::to_writer(&mut writer, &CanonicalSource(value))?;
    Ok(writer
        .hash
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
pub(crate) fn load(
    catalogue: &Catalogue,
    id: &str,
    kind: Kind,
    sources: &mut Vec<Arc<DefinitionSource>>,
) -> Result<Definition, Error> {
    let result = (|| {
        let entry = catalogue
            .entry(id)
            .ok_or_else(|| invalid(id, "unknown selection ID"))?;
        if entry.kind != kind {
            return Err(invalid(id, "wrong definition kind for selection"));
        }
        load_entry(catalogue, entry, sources)
    })();
    result.map_err(|source| Error::Definition {
        id: id.into(),
        source: Box::new(source),
    })
}
fn load_entry(
    catalogue: &Catalogue,
    entry: &Entry,
    sources: &mut Vec<Arc<DefinitionSource>>,
) -> Result<Definition, Error> {
    let value = catalogue.definition(&entry.id)?;
    let evaluated_sha256 = source_hash(&value)?;
    let definition = model::decode(entry.kind, value)?;
    sources.push(Arc::new(DefinitionSource {
        id: entry.id.clone(),
        module: entry.module.clone(),
        evaluated_sha256,
        embedded_authority: None,
    }));
    Ok(definition)
}

fn forbidden(paths: &[String], target: &str) -> bool {
    paths.iter().any(|p| {
        p == target
            || target
                .strip_prefix(p)
                .is_some_and(|rest| rest.starts_with('.'))
    })
}
fn fields_declare(fields: &BTreeMap<String, FieldRule>, target: &str) -> bool {
    fields.iter().any(|(name, rule)| {
        name == target
            || target
                .strip_prefix(name)
                .and_then(|s| s.strip_prefix('.'))
                .is_some_and(|rest| {
                    rule.cardinality == Cardinality::Array
                        || fields_declare(&rule.fields, rest)
                        || forbidden(&rule.forbidden, rest)
                        || rule
                            .variant
                            .iter()
                            .chain(&rule.value_variants)
                            .any(|v| variant_declares(v, rest))
                })
    })
}
fn variant_declares(v: &TaggedVariant, target: &str) -> bool {
    v.cases.values().chain(v.untagged.iter()).any(|case| {
        fields_declare(&case.fields, target)
            || forbidden(&case.forbidden, target)
            || case
                .variant
                .as_deref()
                .is_some_and(|v| variant_declares(v, target))
    })
}
fn declares(schema: &FieldSchema, target: &str) -> bool {
    fields_declare(&schema.fields, target)
        || schema
            .variant
            .iter()
            .chain(&schema.value_variants)
            .any(|v| variant_declares(v, target))
        || schema
            .if_present
            .values()
            .any(|c| fields_declare(&c.fields, target))
}
fn overlay(
    compiler: &SchemaCompiler,
    requirements: Requirements,
    schema: Option<FieldSchema>,
    reserved: &[&str],
) -> Result<Arc<Overlay>, Error> {
    if schema
        .as_ref()
        .is_some_and(|s| reserved.iter().any(|p| declares(s, p)))
    {
        return Err(invalid(
            "selection",
            "reserved classification field redefined by schema",
        ));
    }
    Ok(Arc::new(Overlay {
        requirements: compiler.compile_requirements(requirements)?,
        fields: schema.map(|s| compiler.compile(s)).transpose()?,
    }))
}
/// Admit a package profile without selecting an event. Class-name resolution is
/// performed by package admission against the composed catalogue.
pub(crate) fn admit_profile(
    compiler: &SchemaCompiler,
    profile: crate::model::definitions::ProfileDef,
) -> Result<(), Error> {
    if !super::records::name_valid(&profile.name)
        || profile.classes.as_ref().is_some_and(|classes| {
            classes.is_empty()
                || classes.iter().collect::<BTreeSet<_>>().len() != classes.len()
                || classes
                    .iter()
                    .any(|c| !super::records::name_valid(c) || c.starts_with('_'))
        })
    {
        return Err(invalid(&profile.name, "invalid profile name or class list"));
    }
    overlay(
        compiler,
        profile.requirements,
        profile.schema,
        &["ecspect.class", "ecspect.activity"],
    )?;
    Ok(())
}
impl ValidationPlan {
    /// Compile trusted Nickel definitions once. All object declarations are admitted
    /// together; unrelated event/profile bodies are not evaluated. Uses the SDK's
    /// pinned ECS/policies, not caller-supplied replacement references.
    /// Explicit profile class lists resolve globally unique names, then require
    /// each referenced class to belong to the profile's domain.
    /// Referenced declarations are source-bound, but only the selected event's
    /// constraints are compiled and applied; this is not whole-catalogue admission.
    ///
    /// # Errors
    /// Refuses wrong IDs/kinds, incompatible metadata, unsupported constraints and
    /// bounded-source violations. Nickel evaluation itself is trusted, not sandboxed.
    pub fn compile(catalogue: &Catalogue, selection: &Selection) -> Result<Self, Error> {
        Self::compile_many(catalogue, std::slice::from_ref(selection))?
            .pop()
            .ok_or_else(|| invalid("selection", "missing compiled plan"))
    }

    /// Admit shared objects once and reuse immutable selected event/profile plans
    /// within this call. Activities, applicability and diagnostic source positions
    /// remain selection-specific; independent calls reload their sources.
    pub fn compile_many(
        catalogue: &Catalogue,
        selections: &[Selection],
    ) -> Result<Vec<Self>, Error> {
        if selections.is_empty() || selections.len() > 64 {
            return Err(invalid("selection", "between 1 and 64 selections required"));
        }
        let root = catalogue.repository_root()?;
        let composition = packages::verify(root)?.map(Arc::new);
        // A standalone selection may use a minimal catalogue without release,
        // reference or correspondence directories. Composed roots have their own
        // complete inventory; dataset compilation owns the full snapshot contract.
        let check = || packages::check_sources(root, composition.as_deref());
        check()?;
        let fresh = Catalogue::load(root)?;
        let plans = Self::compile_many_observed(
            &fresh,
            selections,
            &mut |_| check(),
            None,
            None,
            composition.as_ref(),
        )?;
        check()?;
        Ok(plans)
    }

    pub(crate) fn compile_many_observed(
        catalogue: &Catalogue,
        selections: &[Selection],
        observer: &mut dyn FnMut(CompilationProgress) -> Result<(), Error>,
        event_names: Option<BTreeMap<String, Vec<String>>>,
        contexts: Option<&[(&str, &str)]>,
        composition: Option<&Arc<Composition>>,
    ) -> Result<Vec<Self>, Error> {
        check_selection_count(selections, contexts)?;
        SelectionPreparation::new(catalogue, observer, event_names, composition)?
            .compile(selections, observer, contexts)
    }

    fn compile_with(
        selection: &Selection,
        preparation: &mut prepared::Preparation<'_>,
        object_sources: &[Arc<DefinitionSource>],
        ineligible_replacements: &Arc<BTreeSet<String>>,
        ecs: &Arc<super::ecs_event::Plan>,
        ecs_source: &Arc<DefinitionSource>,
    ) -> Result<Self, Error> {
        let (id, kind) = match selection {
            Selection::Event {
                definition,
                profiles,
                ..
            } => {
                if profiles.len() > 64
                    || profiles.iter().collect::<BTreeSet<_>>().len() != profiles.len()
                {
                    return Err(invalid(
                        "selection",
                        "profiles must be unique and at most 64",
                    ));
                }
                (definition, Kind::Event)
            }
            Selection::State { definition } => (definition, Kind::State),
            Selection::Record { definition } => (definition, Kind::Record),
        };
        let mut sources = Vec::new();
        let mut components = Vec::new();
        let mut retained_references = BTreeSet::new();
        let check = if let Selection::Event {
            activity, profiles, ..
        } = selection
        {
            let event_plan = preparation.event(id, activity, &mut sources)?;
            sources.extend_from_slice(object_sources);
            (|| {
                for profile_id in profiles {
                    let index = sources.len();
                    let compiled = preparation.profile(
                        profile_id,
                        id,
                        &event_plan,
                        &mut sources,
                        &mut retained_references,
                    )?;
                    components.push(Component {
                        source: index,
                        check: Check::Profile(compiled),
                    });
                }
                Ok(Check::Event {
                    plan: event_plan,
                    activity: activity.clone(),
                })
            })()
            .map_err(|source| Error::Definition {
                id: id.clone(),
                source: Box::new(source),
            })?
        } else {
            let target = load(preparation.catalogue, id, kind, &mut sources)?;
            sources.extend_from_slice(object_sources);
            (|| match (target, selection) {
                (Definition::State(state), Selection::State { .. }) => {
                    if !super::records::name_valid(&state.name)
                        || !matches!(
                            state.event_kind.as_str(),
                            "asset" | "state" | "enrichment" | "event"
                        )
                    {
                        return Err(invalid(id, "invalid state name/event.kind"));
                    }
                    if state
                        .requirements
                        .fields
                        .keys()
                        .chain(state.requirements.any_of.iter().flat_map(|g| g.keys()))
                        .any(|p| p == "event.kind")
                    {
                        return Err(invalid(id, "state requirements redefine event.kind"));
                    }
                    Ok(Check::State {
                        kind: state.event_kind,
                        overlay: overlay(
                            preparation.compiler,
                            state.requirements,
                            state.schema,
                            &["event.kind"],
                        )?,
                    })
                }
                (Definition::Record(record), Selection::Record { .. }) => Ok(Check::Record(
                    Box::new(preparation.compiler.compile_record(*record)?),
                )),
                _ => Err(invalid(id, "selection/definition mismatch")),
            })()
            .map_err(|source| Error::Definition {
                id: id.clone(),
                source: Box::new(source),
            })?
        };
        components.insert(0, Component { source: 0, check });
        let ecs_index = sources.len();
        sources.push(Arc::clone(ecs_source));
        Ok(Self {
            sources,
            components,
            ecs: Arc::clone(ecs),
            ecs_source: ecs_index,
            composition: None,
            ineligible_replacements: Arc::clone(ineligible_replacements),
        })
    }
    /// Includes custom declarations and embedded ECS authority; not a release signature.
    /// Shared immutable provenance is borrowed without exposing its storage.
    pub fn sources(&self) -> impl ExactSizeIterator<Item = &DefinitionSource> {
        self.sources.iter().map(Arc::as_ref)
    }
    pub fn composition(&self) -> Option<&Composition> {
        self.composition.as_deref()
    }
    /// Compile existing native object locations across this exact selection.
    /// Only unconditional FieldSchema owners establish coverage. Full context,
    /// lifecycle of projected leaves and relation validation remain required.
    ///
    /// # Errors
    /// Refuses absent/deprecated owners, non-native paths and conflicting layouts.
    pub fn object_selector(&self, path: &str) -> Result<super::NativeObjectSelector, Error> {
        if !self.replacement_is_current_base_field(path) {
            return Err(invalid(
                path,
                "current unconditional native object owner required",
            ));
        }
        self.object_selector_candidate(path)?
            .ok_or_else(|| invalid(path, "explicit native object FieldSchema required"))
    }

    pub(crate) fn implicit_scalar_text_owner(
        &self,
        owner: &str,
        members: &[&str],
        selectors: &[(&str, Option<&str>)],
    ) -> Result<bool, Error> {
        Ok(self.object_selector_candidate(owner)?.is_none()
            && !members.is_empty()
            && members.iter().all(|member| {
                let path = format!("{owner}.{member}");
                // The writer emits a scalar string. A native text field may
                // also admit arrays, but every explicit parent must be scalar.
                self.replacement_is_current_base_field(&path)
                    && self.linked_record_value(
                        "",
                        &path,
                        selectors,
                        super::LinkedRecordValue::Text,
                    )
            }))
    }

    fn object_selector_candidate(
        &self,
        path: &str,
    ) -> Result<Option<super::NativeObjectSelector>, Error> {
        let mut result = None;
        for component in &self.components {
            let candidate = match &component.check {
                Check::Event { plan, .. } => plan.object_selector_candidate(path)?,
                Check::Record(plan) => plan.object_selector_candidate(path)?,
                Check::Profile(o) | Check::State { overlay: o, .. } => o
                    .fields
                    .as_ref()
                    .map(|p| p.object_selector_candidate(path))
                    .transpose()?
                    .flatten(),
            };
            super::object_selection::merge(&mut result, candidate, path)?;
        }
        Ok(result)
    }
    pub(crate) fn check_tree_construction(
        &self,
        spec: &super::trees::TreeConstruction<'_>,
    ) -> Result<(), Error> {
        if !self.object_selector(spec.collection)?.admits_root_array() {
            return Err(invalid(
                spec.collection,
                "tree construction requires an addressable array",
            ));
        }
        let mut found = false;
        for check in self
            .component_schemas()
            .flat_map(|plan| &plan.trees)
            .filter_map(|tree| tree.admits_construction(spec))
        {
            if !check {
                return Err(invalid(
                    spec.tree,
                    "tree construction route differs from native authority",
                ));
            }
            found = true;
        }
        if !found {
            return Err(invalid(
                spec.tree,
                "tree construction requires a native tree",
            ));
        }
        Ok(())
    }

    pub(crate) fn occurrence_geo_point(&self, path: &str) -> bool {
        if !self.replacement_is_current_base_field(path) {
            return false;
        }
        let mut covered = false;
        for component in &self.components {
            let value = match &component.check {
                Check::Event { plan, .. } => plan.occurrence_geo_point(path),
                Check::Record(plan) => plan.occurrence_geo_point(path),
                Check::Profile(o) | Check::State { overlay: o, .. } => {
                    o.fields.as_ref().and_then(|p| p.occurrence_geo_point(path))
                }
            };
            match value {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
    pub(crate) fn occurrence_scalar(&self, path: &str, text: bool) -> bool {
        if !self.replacement_is_current_base_field(path) {
            return false;
        }
        let mut covered = false;
        for component in &self.components {
            let value = match &component.check {
                Check::Event { plan, .. } => plan.occurrence_scalar(path, text),
                Check::Record(plan) => plan.occurrence_scalar(path, text),
                Check::Profile(o) | Check::State { overlay: o, .. } => o
                    .fields
                    .as_ref()
                    .and_then(|p| p.occurrence_scalar(path, text)),
            };
            match value {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
    /// A primitive string reference may select a scalar from a native either-shaped field.
    /// Array-only fields, dictionaries and non-text domains remain inadmissible.
    pub(crate) fn reference_text_value(&self, path: &str) -> bool {
        if !self.replacement_is_current_base_field(path) {
            return false;
        }
        let mut covered = false;
        for component in &self.components {
            let fields = match &component.check {
                Check::Event { plan, .. } => plan.fields.as_ref(),
                Check::Record(plan) => Some(&plan.fields),
                Check::Profile(o) | Check::State { overlay: o, .. } => o.fields.as_ref(),
            };
            match fields.and_then(|p| p.reference_text_value(path)) {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
    /// Typed witness leaves must admit a scalar; other constraints still apply at runtime.
    pub(crate) fn context_witness_scalar(&self, path: &str, kind: &str) -> bool {
        if !self.replacement_is_current_base_field(path) {
            return false;
        }
        let mut covered = false;
        for component in &self.components {
            let fields = match &component.check {
                Check::Event { plan, .. } => plan.fields.as_ref(),
                Check::Record(plan) => Some(&plan.fields),
                Check::Profile(o) | Check::State { overlay: o, .. } => o.fields.as_ref(),
            };
            match fields.and_then(|p| p.context_witness_scalar(path, kind)) {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
    /// Explicit reference-owner scope may prove a variant-only text field.
    /// Retired/custom replacements and contradictory native components still refuse.
    pub(super) fn reference_owner_value(
        &self,
        owner: &str,
        field: &str,
        scope: Option<&(String, String)>,
        kind: OwnerValueKind,
    ) -> bool {
        if self
            .ineligible_replacements
            .contains(&format!("{owner}.{field}"))
        {
            return false;
        }
        let mut covered = false;
        for component in &self.components {
            let fields = match &component.check {
                Check::Event { plan, .. } => plan.fields.as_ref(),
                Check::Record(plan) => Some(&plan.fields),
                Check::Profile(o) | Check::State { overlay: o, .. } => o.fields.as_ref(),
            };
            match fields.and_then(|p| p.reference_owner_value(owner, field, scope, kind)) {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
    /// Check the selected field domain at an admitted owner, or at the document root
    /// with an empty owner. The caller must separately prove ownership of the write.
    pub(crate) fn linked_record_value(
        &self,
        owner: &str,
        member: &str,
        selectors: &[(&str, Option<&str>)],
        kind: super::LinkedRecordValue<'_>,
    ) -> bool {
        let path = if owner.is_empty() {
            member.to_owned()
        } else {
            format!("{owner}.{member}")
        };
        if self.ineligible_replacements.contains(&path) {
            return false;
        }
        let mut covered = false;
        for fields in self.component_schemas() {
            match fields.linked_record_value(owner, member, selectors, kind) {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }

    pub(crate) fn linked_record_accepts_untagged(&self, owner: &str, marker: &str) -> bool {
        if self
            .ineligible_replacements
            .contains(&format!("{owner}.{marker}"))
        {
            return false;
        }
        let mut admitted = false;
        for fields in self.component_schemas() {
            match fields.linked_record_accepts_untagged(owner, marker) {
                Some(false) => return false,
                Some(true) => admitted = true,
                None => {}
            }
        }
        admitted
    }

    pub(crate) fn linked_record_optional_selector(&self, owner: &str, marker: &str) -> bool {
        if self
            .ineligible_replacements
            .contains(&format!("{owner}.{marker}"))
        {
            return false;
        }
        let mut admitted = false;
        for fields in self.component_schemas() {
            match fields.linked_record_optional_selector(owner, marker) {
                Some(false) => return false,
                Some(true) => admitted = true,
                None => {}
            }
        }
        admitted
    }

    pub(crate) fn native_ip_array(&self, path: &str) -> bool {
        !self.ineligible_replacements.contains(path) && self.ecs.native_ip_array(path)
    }
    pub(crate) fn singleton_integer_array(&self, path: &str) -> bool {
        if !self.replacement_is_current_base_field(path) {
            return false;
        }
        let mut covered = false;
        for fields in self.component_schemas() {
            match fields.singleton_integer_array(path) {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
    pub(crate) fn occurrence_integer_array(&self, path: &str) -> bool {
        if !self.replacement_is_current_base_field(path) {
            return false;
        }
        let mut covered = false;
        for fields in self.component_schemas() {
            match fields.occurrence_integer_array(path) {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
    pub(crate) fn occurrence_text_array(&self, path: &str) -> bool {
        if !self.replacement_is_current_base_field(path) {
            return false;
        }
        let mut covered = false;
        for component in &self.components {
            let value = match &component.check {
                Check::Event { plan, .. } => plan.occurrence_text_array(path),
                Check::Record(plan) => plan.occurrence_text_array(path),
                Check::Profile(o) | Check::State { overlay: o, .. } => o
                    .fields
                    .as_ref()
                    .and_then(|p| p.occurrence_text_array(path)),
            };
            match value {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
    // Implicit structural prefixes are scalar JSON objects; declared ancestors
    // must also be scalar. A separately authored object owner is not required.
    pub(crate) fn singleton_scalar(&self, path: &str, text: bool) -> bool {
        if !self.replacement_is_current_base_field(path) {
            return false;
        }
        let mut covered = false;
        for component in &self.components {
            let value = match &component.check {
                Check::Event { plan, .. } => plan.singleton_scalar(path, text),
                Check::Record(plan) => plan.singleton_scalar(path, text),
                Check::Profile(o) | Check::State { overlay: o, .. } => o
                    .fields
                    .as_ref()
                    .and_then(|p| p.singleton_scalar(path, text)),
            };
            match value {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
    // An event-level array still requires one scalar path through its owners.
    pub(crate) fn singleton_text_array(&self, path: &str) -> bool {
        if !self.replacement_is_current_base_field(path) {
            return false;
        }
        let mut covered = false;
        for component in &self.components {
            let value = match &component.check {
                Check::Event { plan, .. } => plan.singleton_text_array(path),
                Check::Record(plan) => plan.singleton_text_array(path),
                Check::Profile(o) | Check::State { overlay: o, .. } => {
                    o.fields.as_ref().and_then(|p| p.singleton_text_array(path))
                }
            };
            match value {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
    pub(crate) fn replacement_is_current_base_field(&self, path: &str) -> bool {
        self.covers_native_field(path) && !self.ineligible_replacements.contains(path)
    }
    /// Check finite proposed values against every compiled scalar constraint.
    /// Relations and complete caller context still require runtime validation.
    pub(crate) fn admits_projection_scalar(
        &self,
        path: &str,
        value: crate::raw_document::RawNode<'_>,
    ) -> bool {
        self.admits_projection_scalar_in_scope(path, value, true, false)
    }
    /// Common constraints remain compile-time checks; the entire candidate still
    /// passes all conditional constraints at projection, before it is returned.
    pub(crate) fn admits_unconditional_projection_scalar(
        &self,
        path: &str,
        value: crate::raw_document::RawNode<'_>,
    ) -> bool {
        self.admits_projection_scalar_in_scope(path, value, false, false)
    }
    /// Admit a scalar inside independently selected object occurrences. This
    /// checks every finite domain and refinement; it does not select an owner
    /// or replace validation of the complete candidate.
    pub(crate) fn admits_projection_occurrence(
        &self,
        path: &str,
        value: crate::raw_document::RawNode<'_>,
    ) -> bool {
        self.admits_projection_scalar_in_scope(path, value, true, true)
    }
    /// Admit a value under a reference-verified object occurrence.
    /// The complete candidate validates the actual variant and its relations.
    pub(crate) fn admits_contextual_projection_occurrence(
        &self,
        path: &str,
        value: crate::raw_document::RawNode<'_>,
    ) -> bool {
        self.admits_projection_scalar_in_scope(path, value, false, true)
    }
    fn admits_projection_scalar_in_scope(
        &self,
        path: &str,
        value: crate::raw_document::RawNode<'_>,
        check_all_branches: bool,
        allow_array_parents: bool,
    ) -> bool {
        self.components.iter().all(|c| match &c.check {
            Check::Event { plan, .. } => {
                plan.admits_projection_scalar(path, value, check_all_branches, allow_array_parents)
            }
            Check::Record(plan) => {
                plan.admits_projection_scalar(path, value, check_all_branches, allow_array_parents)
            }
            Check::Profile(o) | Check::State { overlay: o, .. } => {
                o.requirements.admits_projection_scalar(
                    path,
                    value,
                    check_all_branches,
                    allow_array_parents,
                ) && o.fields.as_ref().is_none_or(|p| {
                    p.admits_projection_scalar(path, value, check_all_branches, allow_array_parents)
                })
            }
        })
    }
    pub(crate) fn covers_exact_json_value(&self, path: &str) -> bool {
        self.components.iter().any(|c| match &c.check {
            Check::Event { plan, .. } => plan.covers_exact_json_value(path),
            Check::Record(plan) => plan.covers_exact_json_value(path),
            Check::Profile(o) | Check::State { overlay: o, .. } => o
                .fields
                .as_ref()
                .is_some_and(|p| p.covers_exact_json_value(path)),
        })
    }
    pub(crate) fn covers_exact_json_object(&self, path: &str) -> bool {
        self.components.iter().any(|c| match &c.check {
            Check::Event { plan, .. } => plan.covers_exact_json_object(path),
            Check::Record(plan) => plan.covers_exact_json_object(path),
            Check::Profile(o) | Check::State { overlay: o, .. } => o
                .fields
                .as_ref()
                .is_some_and(|p| p.covers_exact_json_object(path)),
        })
    }
    pub(crate) fn covers_native_field(&self, path: &str) -> bool {
        self.components.iter().any(|c| match &c.check {
            Check::Event { plan, .. } => plan.covers_native_field(path),
            Check::Record(plan) => plan.covers_native_field(path),
            Check::Profile(o) | Check::State { overlay: o, .. } => {
                o.requirements.requirements().fields.contains_key(path)
                    || o.fields
                        .as_ref()
                        .is_some_and(|p| p.covers_native_field(path))
            }
        })
    }
    /// Original requirements, including complete alternatives and semantic needs.
    pub fn requirements(&self) -> impl Iterator<Item = (&DefinitionSource, &Requirements)> {
        self.components.iter().filter_map(|c| {
            let o = match &c.check {
                Check::Profile(o) | Check::State { overlay: o, .. } => o,
                _ => return None,
            };
            Some((
                self.sources[c.source].as_ref(),
                o.requirements.requirements(),
            ))
        })
    }
    /// Parse once without losing numeric tokens or duplicate keys.
    pub fn validate_raw(&self, bytes: &[u8]) -> Result<ValidationReport<'_>, Error> {
        Ok(self.validate(&RawDocument::parse(bytes)?))
    }
    /// Check selected constraints and native domains of present known ECS fields.
    ///
    /// Input is canonical nested JSON. Flat or mixed keys need the explicit
    /// [`Self::with_flat_keys`] adapter; literal dictionary keys remain literal.
    /// The borrowed original document and exact numeric tokens are preserved.
    /// Destination representation and confirmed publication remain separate gates.
    pub fn validate(&self, document: &RawDocument<'_>) -> ValidationReport<'_> {
        self.validate_fresh_context(document, None)
    }

    pub(crate) fn validate_fresh_context(
        &self,
        document: &RawDocument<'_>,
        fresh_root: Option<&str>,
    ) -> ValidationReport<'_> {
        let mut diagnostics = Vec::new();
        for component in &self.components {
            let mut findings = match &component.check {
                Check::Event { plan, activity } => {
                    let mut out = plan.validate_fresh_context(document, fresh_root);
                    if document
                        .root()
                        .get("ecspect")
                        .and_then(|n| n.get("activity"))
                        .and_then(|n| n.string())
                        != Some(activity.as_str())
                    {
                        diagnostic(
                            &mut out,
                            "selected_activity",
                            "/ecspect/activity",
                            "exact selected activity is required",
                        );
                    }
                    out
                }
                Check::Record(plan) => plan.validate_fresh_context(document, fresh_root),
                Check::Profile(o) | Check::State { overlay: o, .. } => {
                    let pending = match &component.check {
                        Check::State { .. } => fresh_root.filter(|root| *root == "registry"),
                        _ => None,
                    };
                    let mut out = o.requirements.validate_before_fresh_root(document, pending);
                    if let Some(fields) = &o.fields {
                        out.extend(fields.validate_fresh_context(document, fresh_root));
                    }
                    out
                }
            };
            if let Check::State { kind, .. } = &component.check {
                super::records::unclassified(document, &mut findings);
                if document
                    .root()
                    .get("event")
                    .and_then(|n| n.get("kind"))
                    .and_then(|n| n.string())
                    != Some(kind.as_str())
                {
                    diagnostic(
                        &mut findings,
                        "state_kind",
                        "/event/kind",
                        "selected state event.kind is required",
                    );
                }
            }
            diagnostics.extend(findings.into_iter().map(|diagnostic| SourceDiagnostic {
                source: &self.sources[component.source],
                diagnostic,
            }));
        }
        // Keep the selected declaration's stronger diagnostic if it already
        // reports the same domain violation at the same occurrence.
        let existing: BTreeSet<_> = diagnostics
            .iter()
            .map(|item| (item.diagnostic.code, item.diagnostic.path.clone()))
            .collect();
        diagnostics.extend(
            self.ecs
                .validate(document)
                .into_iter()
                .filter_map(|diagnostic| {
                    (!existing.contains(&(diagnostic.code, diagnostic.path.clone()))).then_some(
                        SourceDiagnostic {
                            source: &self.sources[self.ecs_source],
                            diagnostic,
                        },
                    )
                }),
        );
        ValidationReport {
            diagnostics,
            semantics: SemanticStatus::NotEvaluated,
            catalogue_advisories: self.composition().map_or(&[], Composition::deprecations),
        }
    }
}

impl ValidationPlan {
    /// Prepare explicit compatibility policy without changing nested validation.
    pub fn flat_key_policy(&self) -> Result<crate::raw_document::FlatKeyPolicy, Error> {
        let mut policy = crate::raw_document::FlatKeyPolicy::default();
        self.ecs.add_flat_keys(&mut policy)?;
        super::flat_keys::classification(&mut policy)?;
        policy.insert("event.kind", crate::raw_document::KeyBoundary::Leaf)?;
        for component in &self.components {
            match &component.check {
                Check::Event { plan, .. } => plan.add_flat_keys(&mut policy)?,
                Check::Profile(overlay) | Check::State { overlay, .. } => {
                    overlay.requirements.add_flat_keys(&mut policy)?;
                    if let Some(fields) = &overlay.fields {
                        fields.add_flat_keys(&mut policy)?;
                    }
                }
                Check::Record(plan) => plan.add_flat_keys(&mut policy)?,
            }
        }
        Ok(policy)
    }
}

impl ValidationPlan {
    pub(crate) fn temporal_scalar(&self, path: &str, date: bool) -> bool {
        if !self.replacement_is_current_base_field(path) {
            return false;
        }
        let mut covered = false;
        for component in &self.components {
            let value = match &component.check {
                Check::Event { plan, .. } => plan.temporal_scalar(path, date),
                Check::Record(plan) => plan.temporal_scalar(path, date),
                Check::Profile(o) | Check::State { overlay: o, .. } => o
                    .fields
                    .as_ref()
                    .and_then(|p| p.temporal_scalar(path, date)),
            };
            match value {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
}

impl ValidationPlan {
    /// Union of selected event, profile, state or record shapes. Native validation remains mandatory.
    pub fn mapping_shape(&self) -> Result<super::MappingShape, Error> {
        let mut builder = super::mapping_shape::Builder::default();
        self.add_mapping(&mut builder)?;
        Ok(builder.finish())
    }
    pub(crate) fn add_mapping(
        &self,
        builder: &mut super::mapping_shape::Builder,
    ) -> Result<(), Error> {
        for component in &self.components {
            match &component.check {
                Check::Event { plan, .. } => plan.add_mapping(builder)?,
                Check::Record(plan) => plan.add_mapping(builder)?,
                Check::Profile(overlay) | Check::State { overlay, .. } => {
                    overlay.requirements.add_mapping(builder)?;
                    if let Some(fields) = &overlay.fields {
                        builder.schema(fields)?;
                    }
                }
            }
            if matches!(component.check, Check::State { .. }) {
                builder.declared("event.kind", "keyword", super::MappingCardinality::Scalar)?;
            }
        }
        Ok(())
    }
    pub(crate) fn mapping_source_fingerprint(&self) -> Result<String, Error> {
        let components: Vec<_> = self
            .components
            .iter()
            .map(|component| {
                let (kind, choice) = match &component.check {
                    Check::Event { activity, .. } => ("event", activity.as_str()),
                    Check::Profile(_) => ("profile", ""),
                    Check::State { kind, .. } => ("state", kind.as_str()),
                    Check::Record(plan) => ("record", plan.name()),
                };
                serde_json::json!({"source":component.source,"kind":kind,"choice":choice})
            })
            .collect();
        let composition = self
            .composition()
            .map(Composition::fingerprint)
            .transpose()?;
        let identity = serde_json::json!({"format_version":1,"sources":self.sources().collect::<Vec<_>>(),"components":components,"composition":composition});
        source_hash(&identity)
    }
}

mod json_schema_export;

impl ValidationPlan {
    /// Check an exact compiled native reference across this selection. Every
    /// component declaring the binding must agree on its paths and value domain.
    /// This declaration check retains conditional routes; occurrence, lifecycle
    /// and complete candidate validation remain separate gates.
    ///
    /// # Errors
    /// Refuses missing or conflicting bindings, alternatives and wrong domains.
    pub fn check_reference_binding(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        kind: Option<crate::model::relations::ValueType>,
    ) -> Result<(), Error> {
        self.check_reference_target(binding, source, target, kind, false)
            .map(|_| ())
    }
    /// Conditions read by an exact named primitive reference, for collision checks
    /// before inserting its absent leaf. Full candidate validation resolves the leaf.
    pub(crate) fn reference_insertion_conditions(
        &self,
        binding: &str,
        source: &str,
        target: &str,
    ) -> Result<Vec<String>, Error> {
        self.check_reference_binding(
            binding,
            source,
            target,
            Some(crate::model::relations::ValueType::String),
        )?;
        let mut conditions = Vec::new();
        for component in &self.components {
            let fields = match &component.check {
                Check::Event { plan, .. } => plan.fields.as_ref(),
                Check::Record(plan) => Some(&plan.fields),
                Check::Profile(overlay) | Check::State { overlay, .. } => overlay.fields.as_ref(),
            };
            if let Some(fields) = fields {
                conditions.extend(fields.reference_insertion_conditions(binding)?);
            }
        }
        Ok(conditions)
    }
    /// Resolve a finite keyword domain even when its shape is declared inside a variant.
    pub(crate) fn required_keyword_domain(&self, path: &str) -> Result<Vec<String>, Error> {
        fn visit(
            body: &super::Body,
            suffix: &str,
            path: &str,
            domain: &mut Option<BTreeSet<String>>,
        ) -> Result<(), Error> {
            if let Some(field) = body.fields.get(suffix) {
                let missing = || invalid(path, "expected a finite native keyword domain");
                if field.kind != "keyword" {
                    return Err(missing());
                }
                if !field.values.is_empty() {
                    let values = field
                        .values
                        .iter()
                        .map(|value| match value {
                            super::Literal::String(text) => Ok(text.clone()),
                            _ => Err(missing()),
                        })
                        .collect::<Result<BTreeSet<_>, _>>()?;
                    if domain.as_ref().is_some_and(|prior| *prior != values) {
                        return Err(invalid(path, "selected keyword vocabularies disagree"));
                    }
                    *domain = Some(values);
                }
            }
            for (name, field) in &body.fields {
                if let Some(rest) = suffix
                    .strip_prefix(name)
                    .and_then(|tail| tail.strip_prefix('.'))
                    && let Some(child) = &field.body
                {
                    visit(child, rest, path, domain)?;
                }
            }
            for child in body
                .variants
                .iter()
                .flat_map(|variant| variant.flat_key_bodies())
                .chain(body.when_present.iter().map(|(_, child)| child))
            {
                visit(child, suffix, path, domain)?;
            }
            Ok(())
        }

        let mut domain = None;
        for schema in self.component_schemas() {
            visit(&schema.body, path, path, &mut domain)?;
        }
        domain
            .map(|values| values.into_iter().collect())
            .ok_or_else(|| invalid(path, "expected a finite native keyword domain"))
    }

    pub(crate) fn admits_environment_projection(
        &self,
        name: &str,
        owner: &str,
        values: &str,
        separators: &str,
    ) -> bool {
        if [values, separators].into_iter().any(|field| {
            self.ineligible_replacements
                .contains(&format!("{owner}.{field}"))
        }) {
            return false;
        }
        let mut bindings = self
            .component_schemas()
            .flat_map(|schema| &schema.environment)
            .filter_map(|binding| binding.admits_projection(name, owner, values, separators));
        bindings.next() == Some(true) && bindings.all(|matched| matched)
    }

    fn component_schemas(&self) -> impl Iterator<Item = &SchemaPlan> {
        self.components
            .iter()
            .filter_map(|component| match &component.check {
                Check::Event { plan, .. } => plan.fields.as_ref(),
                Check::Record(plan) => Some(&plan.fields),
                Check::Profile(overlay) | Check::State { overlay, .. } => overlay.fields.as_ref(),
            })
    }

    /// Match an occurrence through one compiled native binding, including its guards.
    pub(crate) fn named_reference_matches(
        &self,
        root: crate::raw_document::RawNode<'_>,
        binding: &str,
        source: &str,
        target: &str,
    ) -> bool {
        let mut matched = false;
        let mut diagnostics = Vec::new();
        for reference in self
            .component_schemas()
            .flat_map(|schema| &schema.references)
            .filter(|reference| reference.name() == binding)
        {
            reference.check_with_matches(
                root,
                &mut diagnostics,
                |from, to| matched |= from == source && to == target,
                |_| {},
            );
        }
        matched && diagnostics.is_empty()
    }

    /// Resolve original native owner links before extending a shared object pool.
    /// Unresolved references or failed ownership guards cannot authorize reuse.
    pub(crate) fn referenced_collection_objects(
        &self,
        root: crate::raw_document::RawNode<'_>,
        collection: &str,
    ) -> Option<BTreeSet<String>> {
        let mut targets = BTreeSet::new();
        let mut diagnostics = Vec::new();
        let mut guards_valid = true;
        let prefix = format!("/{}/", collection.replace('.', "/"));
        for fields in self.component_schemas() {
            for reference in fields
                .references
                .iter()
                .filter(|reference| reference.targets_object_collection(collection))
            {
                reference.check_with_matches(
                    root,
                    &mut diagnostics,
                    |_, target| {
                        if target.starts_with(&prefix) {
                            targets.insert(target.to_owned());
                        }
                    },
                    |_| guards_valid = false,
                );
            }
        }
        (guards_valid && diagnostics.is_empty()).then_some(targets)
    }

    /// Declaration admission is separate from occurrence and complete candidate checks.
    pub(crate) fn check_inline_record_construction(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        select_alternative: bool,
    ) -> Result<(), Error> {
        self.check_reference_target(binding, source, target, None, select_alternative)
            .map(|_| ())
    }

    /// Admit an explicit native collection where routes may offer alternatives.
    pub(crate) fn check_selected_inline_record_target(
        &self,
        binding: &str,
        source: &str,
        target: &str,
    ) -> Result<(), Error> {
        let mut found = false;
        for reference in self
            .component_schemas()
            .flat_map(|fields| &fields.references)
            .filter(|reference| reference.name() == binding)
        {
            reference.check_selected_inline_record_target(source, target)?;
            found = true;
        }
        if !found {
            return Err(invalid(
                binding,
                "selected inline reference missing from native plan",
            ));
        }
        Ok(())
    }

    pub(crate) fn check_inline_record_backlink(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        inverse: &str,
        select_alternative: bool,
    ) -> Result<(), Error> {
        let mut found = false;
        for reference in self
            .component_schemas()
            .flat_map(|fields| &fields.references)
            .filter(|reference| reference.name() == binding)
        {
            reference.check_target_backlink(source, target, inverse, select_alternative)?;
            found = true;
        }
        if !found {
            return Err(invalid(
                binding,
                "native reference with backlink missing from selection",
            ));
        }
        Ok(())
    }

    pub(crate) fn check_inline_record_list(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        inverse: Option<&str>,
        select_alternative: bool,
    ) -> Result<(), Error> {
        if !self.singleton_text_array(source) {
            return Err(invalid(
                binding,
                "reference list requires a native singleton text array",
            ));
        }
        let mut found = false;
        for reference in self
            .component_schemas()
            .flat_map(|fields| &fields.references)
            .filter(|reference| reference.name() == binding)
        {
            reference.check_inline_record_list(source, target, inverse, select_alternative)?;
            found = true;
        }
        if !found {
            return Err(invalid(
                binding,
                "native reference list missing from selection",
            ));
        }
        Ok(())
    }

    pub(crate) fn check_inline_text_construction(
        &self,
        binding: &str,
        source: &str,
        target: &str,
    ) -> Result<(), Error> {
        self.check_reference_target(
            binding,
            source,
            target,
            Some(crate::model::relations::ValueType::String),
            false,
        )
        .map(|_| ())
    }

    pub(crate) fn check_inline_text_alternative(
        &self,
        binding: &str,
        source: &str,
        target: &str,
    ) -> Result<(), Error> {
        self.check_reference_target(
            binding,
            source,
            target,
            Some(crate::model::relations::ValueType::String),
            true,
        )
        .map(|_| ())
    }

    /// Every declaring component must resolve each generated reference to the exact
    /// constructed target. The ordinary validator retains predicates, alternatives,
    /// ownership, required target fields and mirror checks.
    pub(crate) fn verify_constructed_inline_links(
        &self,
        binding: &str,
        expected: &[(&str, &str)],
        document: &crate::raw_document::RawDocument<'_>,
    ) -> Result<(), Error> {
        if expected.len() > 4096
            || expected
                .iter()
                .any(|(source, target)| source.len() > 4096 || target.len() > 4096)
        {
            return Err(invalid(
                binding,
                "inline reference verification budget exceeded",
            ));
        }
        let expected: BTreeMap<_, _> = expected.iter().copied().collect();
        let mut declared = false;
        for reference in self
            .component_schemas()
            .flat_map(|fields| &fields.references)
            .filter(|reference| reference.name() == binding)
        {
            declared = true;
            let mut found = BTreeSet::new();
            let mut diagnostics = Vec::new();
            let mut guard_failed = false;
            reference.check_with_matches(
                document.root(),
                &mut diagnostics,
                |source, target| {
                    if expected.get(source).is_some_and(|value| *value == target) {
                        found.insert(source.to_owned());
                    }
                },
                |_| guard_failed = true,
            );
            if guard_failed || !diagnostics.is_empty() || found.len() != expected.len() {
                return Err(invalid(
                    binding,
                    "constructed inline reference is absent, inactive or selects another target",
                ));
            }
        }
        if !declared {
            return Err(invalid(binding, "inline reference binding missing"));
        }
        Ok(())
    }

    /// Distinct compiled source occurrences cannot claim the same constructed owner.
    /// The candidate must already have passed ordinary structural validation.
    pub(crate) fn has_competing_inline_reference(
        &self,
        document: &crate::raw_document::RawDocument<'_>,
        source: &str,
        target: &str,
    ) -> bool {
        self.component_schemas()
            .flat_map(|fields| &fields.references)
            .any(|reference| {
                let mut competing = false;
                reference.check_with_matches(
                    document.root(),
                    &mut Vec::new(),
                    |from, to| {
                        if to == target && from != source {
                            competing = true;
                        }
                    },
                    |_| {},
                );
                competing
            })
    }

    pub(crate) fn check_record_link_construction(
        &self,
        binding: &str,
        owner: (&str, &str),
        target: (&str, &str),
        scope: (&str, &str),
        source_array: bool,
    ) -> Result<(), Error> {
        let mut declarations = self
            .component_schemas()
            .filter(|fields| fields.has_record_link(binding))
            .peekable();
        if declarations.peek().is_none() {
            return Err(invalid(binding, "record link binding missing"));
        }
        for fields in declarations {
            fields.check_record_link_construction(binding, owner, target, scope, source_array)?;
        }
        Ok(())
    }

    pub(crate) fn check_grouped_record_link_construction(
        &self,
        binding: &str,
        owner: (&str, &str),
        target: (&str, &str),
        scope: (&str, &str),
    ) -> Result<(), Error> {
        let mut declarations = self
            .component_schemas()
            .filter(|fields| fields.has_record_link(binding))
            .peekable();
        if declarations.peek().is_none() {
            return Err(invalid(binding, "grouped record link binding missing"));
        }
        for fields in declarations {
            fields.check_grouped_record_link_construction(binding, owner, target, scope)?;
        }
        Ok(())
    }

    /// Index an explicitly named scalar object association in the original document.
    /// Every component declaring the binding must admit its rows and owners.
    /// This does not validate the complete document or establish source semantics.
    ///
    /// # Errors
    /// Rejects unknown bindings, non-unique/many/primitive endpoints, invalid rows,
    /// inconsistent component declarations, or the bounded index budget.
    pub fn record_link_index<'a>(
        &self,
        binding: &str,
        owner: &str,
        target: &str,
        document: &'a RawDocument<'_>,
    ) -> Result<super::NativeRecordLinkIndex<'a>, Error> {
        let mut result: Option<super::NativeRecordLinkIndex<'a>> = None;
        for fields in self
            .component_schemas()
            .filter(|fields| fields.has_record_link(binding))
        {
            let next = fields.record_link_index(binding, owner, target, document)?;
            if let Some(current) = &mut result {
                current.intersect(next)?;
            } else {
                result = Some(next);
            }
        }
        result.ok_or_else(|| invalid(binding, "record link binding missing"))
    }
    /// Group original native rows by owner without merging equal targets or values.
    /// Every declaring component must admit the rows and selected owners.
    /// This validates the binding only, not the entire event or source-array identity.
    ///
    /// # Errors
    /// Rejects unknown bindings, array/primitive endpoints, invalid rows,
    /// inconsistent components or bounded-index exhaustion.
    pub fn record_link_groups<'a>(
        &self,
        binding: &str,
        owner: &str,
        target: &str,
        document: &'a RawDocument<'_>,
    ) -> Result<super::NativeRecordLinkGroups<'a>, Error> {
        let mut result: Option<super::NativeRecordLinkGroups<'a>> = None;
        for fields in self
            .component_schemas()
            .filter(|fields| fields.has_record_link(binding))
        {
            let next = fields.record_link_groups(binding, owner, target, document)?;
            if let Some(current) = &mut result {
                current.intersect(next)?;
            } else {
                result = Some(next);
            }
        }
        result.ok_or_else(|| invalid(binding, "record link binding missing"))
    }

    pub(crate) fn reference_insertion(
        &self,
        binding: &str,
        source: &str,
        target: &str,
    ) -> Result<super::ReferenceInsertionPlan, Error> {
        self.primitive_reference_insertion(
            binding,
            source,
            target,
            crate::model::relations::ValueType::String,
        )
    }
    pub(crate) fn integer_reference_insertion(
        &self,
        binding: &str,
        source: &str,
        target: &str,
    ) -> Result<super::ReferenceInsertionPlan, Error> {
        self.primitive_reference_insertion(
            binding,
            source,
            target,
            crate::model::relations::ValueType::Number,
        )
    }
    fn primitive_reference_insertion(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        value_type: crate::model::relations::ValueType,
    ) -> Result<super::ReferenceInsertionPlan, Error> {
        self.check_reference_binding(binding, source, target, Some(value_type))?;
        let mut insertion = super::ReferenceInsertionPlan::new();
        for component in &self.components {
            let fields = match &component.check {
                Check::Event { plan, .. } => plan.fields.as_ref(),
                Check::Record(plan) => Some(&plan.fields),
                Check::Profile(overlay) | Check::State { overlay, .. } => overlay.fields.as_ref(),
            };
            if let Some(fields) = fields {
                insertion.extend_fields(fields, binding)?;
            }
        }
        Ok(insertion)
    }
    /// Source and target permissions of a constructed record reference must
    /// select the same original owner. The caller must protect returned fields
    /// from writes and still validate the complete generated candidate.
    pub(crate) fn record_origin_insertion(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        owner: &str,
    ) -> Result<(Vec<String>, super::ReferenceInsertionPlan), Error> {
        self.check_reference_binding(binding, source, target, None)?;
        let mut conditions = Vec::new();
        let mut insertion = super::ReferenceInsertionPlan::new();
        for component in &self.components {
            let fields = match &component.check {
                Check::Event { plan, .. } => plan.fields.as_ref(),
                Check::Record(plan) => Some(&plan.fields),
                Check::Profile(overlay) | Check::State { overlay, .. } => overlay.fields.as_ref(),
            };
            if let Some(fields) = fields {
                conditions.extend(fields.reference_insertion_conditions(binding)?);
                insertion.extend_record_owner(fields, binding, owner)?;
            }
        }
        Ok((conditions, insertion))
    }
    /// Origins of records wholly constructed by a projection, checked against
    /// the completed candidate. Original identity/applicability remains a
    /// separate precondition. Only exact ancestor-local references are admitted.
    pub(crate) fn constructed_record_origin(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        owner: &str,
    ) -> Result<(Vec<String>, super::ReferenceInsertionPlan), Error> {
        self.check_reference_binding(binding, source, target, None)?;
        let mut conditions = Vec::new();
        let mut insertion = super::ReferenceInsertionPlan::new();
        for component in &self.components {
            let fields = match &component.check {
                Check::Event { plan, .. } => plan.fields.as_ref(),
                Check::Record(plan) => Some(&plan.fields),
                Check::Profile(overlay) | Check::State { overlay, .. } => overlay.fields.as_ref(),
            };
            if let Some(fields) = fields {
                conditions
                    .extend(insertion.extend_constructed_record_owner(fields, binding, owner)?);
            }
        }
        Ok((conditions, insertion))
    }
    // Branch admission is explicit per chain edge. Every declaring component
    // must admit the same unique path and domain; runtime ownership is separate.
    pub(super) fn check_reference_target(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        kind: Option<crate::model::relations::ValueType>,
        select_alternative: bool,
    ) -> Result<Vec<super::references::SourceAuthority>, Error> {
        let mut found = Vec::new();
        for component in &self.components {
            let fields = match &component.check {
                Check::Event { plan, .. } => plan.fields.as_ref(),
                Check::Record(plan) => Some(&plan.fields),
                Check::Profile(overlay) | Check::State { overlay, .. } => overlay.fields.as_ref(),
            };
            if let Some(fields) = fields
                && fields.check_reference_binding_candidate(
                    binding,
                    source,
                    target,
                    kind,
                    select_alternative,
                )?
            {
                found.extend(fields.reference_sources(binding));
            }
        }
        if !found.is_empty() {
            Ok(found)
        } else {
            Err(invalid(
                binding,
                "native reference binding absent from selection",
            ))
        }
    }
}

impl ValidationPlan {
    pub(crate) fn occurrence_timestamp(&self, path: &str) -> bool {
        if !self.replacement_is_current_base_field(path) {
            return false;
        }
        let mut covered = false;
        for component in &self.components {
            let value = match &component.check {
                Check::Event { plan, .. } => plan.occurrence_timestamp(path),
                Check::Record(plan) => plan.occurrence_timestamp(path),
                Check::Profile(o) | Check::State { overlay: o, .. } => {
                    o.fields.as_ref().and_then(|p| p.occurrence_timestamp(path))
                }
            };
            match value {
                Some(false) => return false,
                Some(true) => covered = true,
                None => {}
            }
        }
        covered
    }
}

impl ValidationPlan {
    pub(crate) fn check_image_tag_reference(
        &self,
        binding: &str,
        source: &str,
        dictionary: crate::model::relations::DictionarySelection,
    ) -> Result<(), Error> {
        let mut found = false;
        for reference in self
            .component_schemas()
            .flat_map(|fields| &fields.references)
            .filter(|reference| reference.name() == binding)
        {
            reference.check_image_tag_reference(source, dictionary)?;
            found = true;
        }
        if !found {
            return Err(invalid(
                binding,
                "Image tag dictionary reference missing from native plan",
            ));
        }
        Ok(())
    }

    pub(crate) fn check_root_container_tag_reference(
        &self,
        binding: &str,
        source: &str,
        dictionary: crate::model::relations::DictionarySelection,
    ) -> Result<(), Error> {
        let mut found = false;
        for entry in self
            .component_schemas()
            .flat_map(|schema| &schema.references)
            .filter(|entry| entry.name() == binding)
        {
            entry.check_root_container_tag_reference(source, dictionary)?;
            found = true;
        }
        if !found {
            return Err(invalid(
                binding,
                "Container tag dictionary binding is absent",
            ));
        }
        Ok(())
    }

    /// Admit the exact primitive target of a single-target native binding.
    pub(crate) fn check_exact_primitive_reference(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        kind: crate::model::relations::ValueType,
    ) -> Result<(), Error> {
        self.check_reference_target(binding, source, target, Some(kind), false)
            .map(|_| ())
    }

    /// Admit one explicit primitive alternative without weakening runtime ownership.
    pub(crate) fn check_primitive_reference_alternative(
        &self,
        binding: &str,
        source: &str,
        target: &str,
        kind: crate::model::relations::ValueType,
    ) -> Result<(), Error> {
        self.check_reference_target(binding, source, target, Some(kind), true)
            .map(|_| ())
    }
}

impl ValidationPlan {
    /// Classification already admitted by the compiled event selection.
    pub(crate) fn selected_event_identity(&self) -> Option<(&str, &str)> {
        self.components
            .iter()
            .find_map(|component| match &component.check {
                Check::Event { plan, activity } => Some((plan.class.as_str(), activity.as_str())),
                _ => None,
            })
    }
}

impl ValidationPlan {
    pub(crate) fn covers_exact_owner_json_value(
        &self,
        owner: &str,
        member: &str,
        scope: Option<&(String, String)>,
    ) -> bool {
        let selectors: Vec<_> = scope
            .iter()
            .map(|pair| (pair.0.as_str(), Some(pair.1.as_str())))
            .collect();
        self.component_schemas()
            .flat_map(|schema| &schema.json_text)
            .any(|binding| binding.covers_exact_owner_json_value(owner, member, &selectors))
    }

    pub(crate) fn covers_exact_owner_subtree_json_value(
        &self,
        owner: &str,
        member: &str,
        selectors: &[(&str, Option<&str>)],
    ) -> bool {
        self.component_schemas()
            .flat_map(|schema| &schema.json_text)
            .any(|binding| binding.covers_exact_owner_subtree_json_value(owner, member, selectors))
    }

    /// All applicable JSON bindings must admit the projected shape at this exact owner leaf.
    pub(crate) fn admits_owner_json_value(
        &self,
        owner: &str,
        member: &str,
        selectors: &[(&str, Option<&str>)],
        object_only: bool,
    ) -> bool {
        let mut admission = None;
        for binding in self
            .component_schemas()
            .flat_map(|schema| &schema.json_text)
        {
            if let Some(value) =
                binding.admits_owner_json_value(owner, member, selectors, object_only)
            {
                admission = Some(admission.unwrap_or(true) && value);
            }
        }
        admission == Some(true)
    }
}
