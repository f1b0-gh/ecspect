//! A typed source index. Definitions are evaluated on demand, not retained expanded.
//! This checks ownership/layout; full semantic catalogue validation is separate.
use crate::{Error, evaluate};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path, PathBuf},
};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
#[serde(try_from = "String")]
pub enum Kind {
    Event,
    NativeObject,
    ExtensionObject,
    Profile,
    State,
    Record,
    Objectives,
    ObjectiveRules,
    Release,
    DatasetConfig,
    Observables,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub kind: Kind,
    pub module: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format_version: u32,
    ecs_version: String,
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
pub(crate) struct DefinitionIdentity {
    pub name: String,
    #[serde(default)]
    pub domain: Option<String>,
}

pub struct Catalogue {
    repository: PathBuf,
    root: PathBuf,
    ecs_version: String,
    entries: BTreeMap<String, Entry>,
}

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

fn source(root: &Path, module: &Path) -> Result<PathBuf, Error> {
    if module.extension().and_then(|e| e.to_str()) != Some("ncl")
        || module
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(invalid(format!(
            "invalid catalogue module: {}",
            module.display()
        )));
    }
    let path = root.join(module).canonicalize()?;
    if !path.starts_with(root) || !path.is_file() {
        return Err(invalid(format!(
            "module escapes catalogue: {}",
            module.display()
        )));
    }
    Ok(path)
}

impl Catalogue {
    /// Load an explicit trusted repository root. Unknown manifest fields fail closed.
    /// This is not a sandbox for untrusted Nickel programs and their imports.
    pub fn load(root: &Path) -> Result<Self, Error> {
        let repository = root.canonicalize()?;
        let root = repository.join("catalogue").canonicalize()?;
        let manifest: Manifest =
            serde_json::from_value(evaluate(&source(&root, Path::new("manifest.ncl"))?, None)?)?;
        if manifest.format_version != 1
            || manifest.ecs_version != "9.5.0"
            || manifest.entries.is_empty()
            || manifest.entries.len() > 100_000
        {
            return Err(invalid(
                "unsupported manifest version, ECS version or entry count",
            ));
        }
        let mut entries = BTreeMap::new();
        let mut modules = BTreeSet::new();
        for entry in manifest.entries {
            if entry.id.len() > 512
                || entry.id.split('/').any(|p| {
                    p.is_empty()
                        || !p
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
                })
            {
                return Err(invalid(format!("invalid catalogue id: {}", entry.id)));
            }
            source(&root, &entry.module)?;
            if !modules.insert(entry.module.clone()) || entries.contains_key(&entry.id) {
                return Err(invalid(format!(
                    "duplicate catalogue id/module: {}",
                    entry.id
                )));
            }
            entries.insert(entry.id.clone(), entry);
        }
        Ok(Self {
            repository,
            root,
            ecs_version: manifest.ecs_version,
            entries,
        })
    }

    /// Decode a declared source with its strict grammar, preserving error context.
    /// This does not perform semantic admission or validate events.
    pub fn typed_definition(&self, id: &str) -> Result<crate::model::Definition, Error> {
        let entry = self
            .entries
            .get(id)
            .ok_or_else(|| invalid(format!("unknown catalogue id: {id}")))?;
        self.definition(id)
            .and_then(|value| crate::model::decode(entry.kind, value))
            .map_err(|source| Error::Definition {
                id: id.into(),
                source: Box::new(source),
            })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn ecs_version(&self) -> &str {
        &self.ecs_version
    }
    /// Indexed lookup of a declared source identity.
    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.entries.get(id)
    }
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.entries.values()
    }

    pub(crate) fn repository_root(&self) -> Result<&Path, Error> {
        Ok(&self.repository)
    }

    /// Read only naming metadata, without forcing unselected schema bodies.
    pub(crate) fn definition_identity(
        &self,
        id: &str,
        evaluator: &mut crate::evaluation::EvaluationSession,
    ) -> Result<DefinitionIdentity, Error> {
        (|| {
            let entry = self
                .entry(id)
                .ok_or_else(|| invalid("unknown identity ID"))?;
            let fields = match entry.kind {
                Kind::Event => "name = d.class, domain = d.domain",
                Kind::Profile => "name = d.name, domain = d.requirements.domain",
                Kind::State => "name = d.name",
                Kind::Record => "name = d.record",
                _ => return Err(invalid("unsupported naming kind")),
            };
            let import = crate::import(&source(&self.root, &entry.module)?, "ncl")?;
            let value = evaluator.evaluate(&format!("let d = ({import}) in {{{fields}}}"))?;
            crate::validation::selection::source_hash(&value)?;
            let identity: DefinitionIdentity = serde_json::from_value(value)?;
            if identity.name.is_empty()
                || identity.name.len() > 512
                || identity
                    .domain
                    .as_ref()
                    .is_some_and(|d| d.is_empty() || d.len() > 512)
            {
                return Err(invalid("invalid or oversized definition identity"));
            }
            Ok(identity)
        })()
        .map_err(|source| Error::Definition {
            id: id.into(),
            source: Box::new(source),
        })
    }

    /// Resolve a declared ID, rechecking its path at evaluation time.
    pub fn definition(&self, id: &str) -> Result<Value, Error> {
        let entry = self
            .entries
            .get(id)
            .ok_or_else(|| invalid(format!("unknown catalogue id: {id}")))?;
        evaluate(&source(&self.root, &entry.module)?, None)
    }

    /// Reuse a bounded interpreter within one metadata request, with the same
    /// fresh module path checks as `definition`. The session is never stored here.
    pub(crate) fn definition_in_session(
        &self,
        id: &str,
        evaluator: &mut crate::evaluation::EvaluationSession,
    ) -> Result<Value, Error> {
        let entry = self
            .entry(id)
            .ok_or_else(|| invalid(format!("unknown catalogue id: {id}")))?;
        let import = crate::import(&source(&self.root, &entry.module)?, "ncl")?;
        evaluator.evaluate(&import)
    }
}

crate::model::string_enum!(Kind {
    Event => "event",
    NativeObject => "native_object",
    ExtensionObject => "extension_object",
    Profile => "profile",
    State => "state",
    Record => "record",
    Objectives => "objectives",
    ObjectiveRules => "objective_rules",
    Release => "release",
    DatasetConfig => "dataset_config",
    Observables => "observables",
});
