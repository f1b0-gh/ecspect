//! One preparation and atomic admission for a bounded dataset batch.
use super::{DatasetConfig, DatasetPlan, DatasetSelection, Release, invalid};
use crate::{
    Error,
    catalogue::{Catalogue, Kind},
    compatibility::{Compatibility, declared_roles},
    compilation::{CompilationPhase, CompilationProgress},
    evaluation::EvaluationSession,
    packages, snapshot,
    validation::{DefinitionSource, Selection, ValidationPlan, selection::source_hash},
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    time::Instant,
};

struct Input<'a> {
    id: &'a str,
    config: DatasetConfig,
    source: DefinitionSource,
}

fn read(catalogue: &Catalogue, id: &str, kind: Kind) -> Result<(Value, DefinitionSource), Error> {
    (|| {
        let entry = catalogue
            .entry(id)
            .filter(|e| e.kind == kind)
            .ok_or_else(|| invalid("unknown dataset/release ID or wrong kind"))?;
        let value = catalogue.definition(id)?;
        let digest = source_hash(&value)?;
        Ok((
            value,
            DefinitionSource {
                id: id.into(),
                module: entry.module.clone(),
                evaluated_sha256: digest,
                embedded_authority: None,
            },
        ))
    })()
    .map_err(|source| Error::Definition {
        id: id.into(),
        source: Box::new(source),
    })
}

pub(super) fn compile(
    catalogue: &Catalogue,
    release_id: &str,
    config_ids: &[&str],
    observer: &mut dyn FnMut(CompilationProgress),
) -> Result<Vec<DatasetPlan>, Error> {
    let started = Instant::now();
    if config_ids.is_empty()
        || config_ids.len() > 64
        || config_ids.iter().collect::<BTreeSet<_>>().len() != config_ids.len()
    {
        return Err(invalid(
            "between 1 and 64 unique dataset configuration IDs required",
        ));
    }
    let root = catalogue.repository_root()?;
    let composition = packages::verify(root)?.map(Arc::new);
    let before = snapshot::capture(root)?;
    packages::check_sources(root, composition.as_deref())?;
    let mut notify = |progress| {
        observer(progress);
        packages::check_sources(root, composition.as_deref())?;
        if snapshot::capture(root)? != before {
            return Err(invalid(
                "maintained sources changed during dataset compilation",
            ));
        }
        Ok(())
    };
    let fresh = Catalogue::load(root)?;
    let catalogue = &fresh;
    // Also checks the root's pinned ECS reference.
    Compatibility::check_root(root)?;
    let (value, release_source) = read(catalogue, release_id, Kind::Release)?;
    let release: Release = serde_json::from_value(value).map_err(|source| Error::Definition {
        id: release_id.into(),
        source: Box::new(source.into()),
    })?;
    release.check().map_err(|source| Error::Definition {
        id: release_id.into(),
        source: Box::new(source),
    })?;
    if composition.as_deref().is_some_and(|composition| {
        composition.release_id() != release_id
            || composition.catalogue_version() != release.version()
    }) {
        return Err(invalid(
            "dataset must select the exact composition release ID and version",
        ));
    }
    let roles = declared_roles(release.ecs_version())?;
    let release = Arc::new(release);
    let mut pending = Vec::with_capacity(config_ids.len());
    let mut datasets = BTreeMap::new();
    for &id in config_ids {
        let (value, source) = read(catalogue, id, Kind::DatasetConfig)?;
        let config: DatasetConfig =
            serde_json::from_value(value).map_err(|source| Error::Definition {
                id: id.into(),
                source: Box::new(source.into()),
            })?;
        config
            .check(id, &release, &roles)
            .map_err(|source| Error::Definition {
                id: id.into(),
                source: Box::new(source),
            })?;
        if let Some(previous) = datasets.insert(config.dataset.clone(), id) {
            return Err(Error::Definition {
                id: id.into(),
                source: Box::new(invalid(&format!(
                    "duplicate dataset {} also declared by {previous}",
                    config.dataset,
                ))),
            });
        }
        pending.push(Input { id, config, source });
    }
    notify(CompilationProgress {
        phase: CompilationPhase::Inputs,
        elapsed: started.elapsed(),
        items: pending.len() + 1,
    })?;
    let started = Instant::now();
    let mut named = 0;
    let mut evaluator = EvaluationSession::default();
    let mut index = BTreeMap::<(Kind, String, String), Vec<String>>::new();
    for entry in catalogue.entries().filter(|e| {
        matches!(
            e.kind,
            Kind::Event | Kind::Profile | Kind::State | Kind::Record
        )
    }) {
        let identity = catalogue.definition_identity(&entry.id, &mut evaluator)?;
        named += 1;
        let domain = if entry.kind == Kind::Profile {
            identity.domain.unwrap_or_default()
        } else {
            String::new()
        };
        index
            .entry((entry.kind, identity.name, domain))
            .or_default()
            .push(entry.id.clone());
    }
    drop(evaluator);
    let resolve = |kind, name: &str, domain: &str| -> Result<String, Error> {
        match index
            .get(&(kind, name.into(), domain.into()))
            .map(Vec::as_slice)
        {
            Some([id]) => Ok(id.clone()),
            Some(ids) => Err(invalid(&format!(
                "ambiguous {kind:?} name {name} in domain {domain}: {} candidates [{}]{}",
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
            ))),
            None => Err(invalid(&format!(
                "unknown {kind:?} name {name} in domain {domain}"
            ))),
        }
    };
    let mut selections = Vec::new();
    let mut contexts = Vec::new();
    for input in &pending {
        for selection in &input.config.selections {
            let resolved = (|| {
                Ok(match selection {
                    DatasetSelection::Event {
                        class,
                        activity,
                        profiles,
                        ..
                    } => Selection::Event {
                        definition: resolve(Kind::Event, class, "")?,
                        activity: activity.clone(),
                        profiles: profiles
                            .iter()
                            .map(|p| resolve(Kind::Profile, &p.name, &p.domain))
                            .collect::<Result<_, _>>()?,
                    },
                    DatasetSelection::State { name, .. } => Selection::State {
                        definition: resolve(Kind::State, name, "")?,
                    },
                    DatasetSelection::Record { name, .. } => Selection::Record {
                        definition: resolve(Kind::Record, name, "")?,
                    },
                })
            })()
            .map_err(|source| Error::Selection {
                configuration: input.id.into(),
                selection: selection.id().into(),
                source: Box::new(source),
            })?;
            selections.push(resolved);
            contexts.push((input.id, selection.id()));
        }
    }
    notify(CompilationProgress {
        phase: CompilationPhase::Names,
        elapsed: started.elapsed(),
        items: named,
    })?;
    let event_names = index
        .into_iter()
        .filter_map(|((kind, name, _), ids)| (kind == Kind::Event).then_some((name, ids)))
        .collect();
    let compiled = ValidationPlan::compile_many_observed(
        catalogue,
        &selections,
        &mut notify,
        Some(event_names),
        Some(&contexts),
        composition.as_ref(),
    )?;
    drop(contexts);
    drop(selections);
    let started = Instant::now();
    let count = compiled.len();
    let mut sources = BTreeMap::new();
    for source in compiled.iter().flat_map(ValidationPlan::sources) {
        if sources
            .insert(&source.id, &source.evaluated_sha256)
            .is_some_and(|previous| previous != &source.evaluated_sha256)
        {
            return Err(invalid("definition changed across selected plans"));
        }
    }
    drop(sources);
    if before != snapshot::capture(root)? {
        return Err(invalid(
            "maintained sources changed during dataset compilation",
        ));
    }
    let mut compiled = compiled.into_iter();
    let mut output = Vec::with_capacity(pending.len());
    for input in pending {
        let mut plans = BTreeMap::new();
        for selection in &input.config.selections {
            let plan = compiled
                .next()
                .ok_or_else(|| invalid("missing compiled dataset selection"))?;
            plans.insert(selection.id().to_owned(), plan);
        }
        let sources: BTreeMap<_, _> = plans
            .values()
            .flat_map(ValidationPlan::sources)
            .map(|s| (&s.id, &s.evaluated_sha256))
            .collect();
        let mut identity = json!({"format":"ecspect-dataset-sources-v1","sdk_version":env!("CARGO_PKG_VERSION"),"snapshot":before.sha256,"release":release_source,"config":input.source,"definitions":sources});
        if let Some(composition) = &composition {
            identity["composition"] = composition.fingerprint()?.into();
        }
        let fingerprint = source_hash(&identity)?;
        output.push(DatasetPlan {
            config: input.config,
            release: Arc::clone(&release),
            config_source: input.source,
            release_source: release_source.clone(),
            plans,
            source_fingerprint: fingerprint,
            catalogue_fingerprint: before.sha256.clone(),
            composition: composition.as_ref().map(Arc::clone),
        });
    }
    if compiled.next().is_some() {
        return Err(invalid("unexpected extra compiled dataset selection"));
    }
    notify(CompilationProgress {
        phase: CompilationPhase::SourceCheck,
        elapsed: started.elapsed(),
        items: count,
    })?;
    Ok(output)
}
