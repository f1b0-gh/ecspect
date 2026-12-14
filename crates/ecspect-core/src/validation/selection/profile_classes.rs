//! Resolve explicit profile class lists once per compilation, not per event.
use super::{Catalogue, Definition, DefinitionSource, Error, Kind, invalid, load};
use crate::evaluation::EvaluationSession;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub(super) struct ClassReferences {
    names: Option<BTreeMap<String, Vec<String>>>,
    resolved: BTreeMap<String, (String, Arc<DefinitionSource>)>,
}

impl ClassReferences {
    pub(super) fn new(names: Option<BTreeMap<String, Vec<String>>>) -> Self {
        Self {
            names,
            resolved: BTreeMap::new(),
        }
    }

    pub(super) fn check(
        &mut self,
        catalogue: &Catalogue,
        classes: &[String],
        domain: &str,
        selected_id: &str,
        sources: &mut Vec<Arc<DefinitionSource>>,
        retained_references: &mut BTreeSet<String>,
    ) -> Result<(), Error> {
        if self.names.is_none() {
            let mut names = BTreeMap::<String, Vec<String>>::new();
            let mut evaluator = EvaluationSession::default();
            for entry in catalogue.entries().filter(|e| e.kind == Kind::Event) {
                let identity = catalogue.definition_identity(&entry.id, &mut evaluator)?;
                names
                    .entry(identity.name)
                    .or_default()
                    .push(entry.id.clone());
            }
            self.names = Some(names);
        }
        for class in classes {
            let candidates = self.names.as_ref().and_then(|names| names.get(class));
            let id = match candidates.map(Vec::as_slice) {
                Some([id]) => id,
                Some(ids) => {
                    return Err(invalid(
                        class,
                        &format!(
                            "ambiguous profile class: {} candidates [{}]{}",
                            ids.len(),
                            ids.iter()
                                .take(16)
                                .map(String::as_str)
                                .collect::<Vec<_>>()
                                .join(", "),
                            if ids.len() > 16 {
                                " (first 16 shown)"
                            } else {
                                ""
                            },
                        ),
                    ));
                }
                None => return Err(invalid(class, "unknown profile class")),
            };
            // The selected declaration is already fully compiled and source-bound.
            if id == selected_id {
                continue;
            }
            if !self.resolved.contains_key(id) {
                let mut reference_sources = Vec::new();
                let Definition::Event(event) =
                    load(catalogue, id, Kind::Event, &mut reference_sources)?
                else {
                    return Err(invalid(id, "expected referenced event class"));
                };
                if event.class != *class {
                    return Err(invalid(id, "class changed during reference resolution"));
                }
                let source = reference_sources
                    .pop()
                    .ok_or_else(|| invalid(id, "missing referenced class provenance"))?;
                self.resolved.insert(id.clone(), (event.domain, source));
            }
            let (resolved_domain, source) = self
                .resolved
                .get(id)
                .ok_or_else(|| invalid(id, "missing resolved class"))?;
            if resolved_domain != domain {
                return Err(invalid(
                    class,
                    "referenced class belongs to a different profile domain",
                ));
            }
            // IDs are globally unique and only this resolver appends other
            // event declarations. Preserve source order without rescanning it.
            if retained_references.insert(id.clone()) {
                sources.push(Arc::clone(source));
            }
        }
        Ok(())
    }
}
