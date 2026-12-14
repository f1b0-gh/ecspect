//! Successful immutable preparation shared only within one compilation call.
use super::{
    Catalogue, Definition, DefinitionSource, Error, EventPlan, Kind, Overlay, SchemaCompiler,
    invalid, load, overlay, profile_classes::ClassReferences,
};
use crate::validation::records::name_valid;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

struct PreparedEvent {
    source: Arc<DefinitionSource>,
    plan: Arc<EventPlan>,
}
struct ProfileApplicability {
    source: Arc<DefinitionSource>,
    name: String,
    domain: String,
    classes: Option<Vec<String>>,
}
struct PreparedProfile {
    applicability: ProfileApplicability,
    overlay: Arc<Overlay>,
}

/// Owned cache; the borrowed view below never owns references into itself.
pub(super) struct Cache {
    events: BTreeMap<String, PreparedEvent>,
    profiles: BTreeMap<String, PreparedProfile>,
    class_references: ClassReferences,
}
impl Cache {
    pub(super) fn new(event_names: Option<BTreeMap<String, Vec<String>>>) -> Self {
        Self {
            events: BTreeMap::new(),
            profiles: BTreeMap::new(),
            class_references: ClassReferences::new(event_names),
        }
    }
}

pub(super) struct Preparation<'a> {
    pub catalogue: &'a Catalogue,
    pub compiler: &'a SchemaCompiler,
    cache: &'a mut Cache,
}

fn definition_error(id: &str, source: Error) -> Error {
    Error::Definition {
        id: id.into(),
        source: Box::new(source),
    }
}

impl ProfileApplicability {
    // Applicability and provenance positions belong to each selection, even
    // though the field constraints themselves can be shared.
    fn check(
        &self,
        catalogue: &Catalogue,
        event_id: &str,
        event: &EventPlan,
        references: &mut ClassReferences,
        sources: &mut Vec<Arc<DefinitionSource>>,
        retained: &mut BTreeSet<String>,
    ) -> Result<(), Error> {
        let id = &self.source.id;
        if !name_valid(&self.name) || self.domain != event.domain() {
            return Err(invalid(id, "invalid profile name or incompatible domain"));
        }
        if let Some(classes) = &self.classes {
            if classes.is_empty()
                || classes.iter().collect::<BTreeSet<_>>().len() != classes.len()
                || !classes.iter().any(|c| c == event.class())
                || classes.iter().any(|c| !name_valid(c) || c.starts_with('_'))
            {
                return Err(invalid(
                    id,
                    "profile excludes selected class or has invalid class list",
                ));
            }
            references.check(
                catalogue,
                classes,
                event.domain(),
                event_id,
                sources,
                retained,
            )?;
        }
        Ok(())
    }
}

impl<'a> Preparation<'a> {
    pub(super) fn new(
        catalogue: &'a Catalogue,
        compiler: &'a SchemaCompiler,
        cache: &'a mut Cache,
    ) -> Self {
        Self {
            catalogue,
            compiler,
            cache,
        }
    }

    pub(super) fn event(
        &mut self,
        id: &str,
        activity: &str,
        sources: &mut Vec<Arc<DefinitionSource>>,
    ) -> Result<Arc<EventPlan>, Error> {
        if let Some(prepared) = self.cache.events.get(id) {
            if !prepared.plan.permits_activity(activity) {
                return Err(definition_error(
                    id,
                    invalid(id, "unknown selected activity"),
                ));
            }
            sources.push(Arc::clone(&prepared.source));
            return Ok(Arc::clone(&prepared.plan));
        }
        let Definition::Event(event) = load(self.catalogue, id, Kind::Event, sources)? else {
            return Err(definition_error(
                id,
                invalid(id, "selection/definition mismatch"),
            ));
        };
        let plan = (|| {
            // Preserve the cold-path refusal ordering: requested activity is
            // checked before metadata/field compilation, just as before reuse.
            if !event.activities.iter().any(|a| a.name == activity) {
                return Err(invalid(id, "unknown selected activity"));
            }
            self.compiler.compile_event(*event).map(Arc::new)
        })()
        .map_err(|error| definition_error(id, error))?;
        let source = sources
            .last()
            .map(Arc::clone)
            .ok_or_else(|| invalid(id, "missing selected event provenance"))?;
        self.cache.events.insert(
            id.into(),
            PreparedEvent {
                source,
                plan: Arc::clone(&plan),
            },
        );
        Ok(plan)
    }

    pub(super) fn profile(
        &mut self,
        id: &str,
        event_id: &str,
        event: &EventPlan,
        sources: &mut Vec<Arc<DefinitionSource>>,
        retained: &mut BTreeSet<String>,
    ) -> Result<Arc<Overlay>, Error> {
        if let Some(prepared) = self.cache.profiles.get(id) {
            sources.push(Arc::clone(&prepared.applicability.source));
            prepared
                .applicability
                .check(
                    self.catalogue,
                    event_id,
                    event,
                    &mut self.cache.class_references,
                    sources,
                    retained,
                )
                .map_err(|error| definition_error(id, error))?;
            return Ok(Arc::clone(&prepared.overlay));
        }
        let Definition::Profile(profile) = load(self.catalogue, id, Kind::Profile, sources)? else {
            return Err(invalid(id, "expected profile"));
        };
        let crate::model::definitions::ProfileDef {
            name,
            requirements,
            classes,
            schema,
        } = *profile;
        let applicability = ProfileApplicability {
            source: sources
                .last()
                .map(Arc::clone)
                .ok_or_else(|| invalid(id, "missing selected profile provenance"))?,
            name,
            domain: requirements.domain.clone(),
            classes,
        };
        let compiled = (|| {
            applicability.check(
                self.catalogue,
                event_id,
                event,
                &mut self.cache.class_references,
                sources,
                retained,
            )?;
            overlay(
                self.compiler,
                requirements,
                schema,
                &["ecspect.class", "ecspect.activity"],
            )
        })()
        .map_err(|error| definition_error(id, error))?;
        self.cache.profiles.insert(
            id.into(),
            PreparedProfile {
                applicability,
                overlay: Arc::clone(&compiled),
            },
        );
        Ok(compiled)
    }
}
