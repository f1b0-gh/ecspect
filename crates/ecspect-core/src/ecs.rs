//! Independent pinned ECS reference shared by catalogue admission and publishers.
use crate::{Error, evaluate, evaluate_expression};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
mod cache;
#[cfg(test)]
mod cache_integration_tests;

const REFERENCE_SOURCE: &str = include_str!("../reference/ecs/9.5.0.ncl");
const REFERENCE_IMPORT: &str = "../../crates/ecspect-core/reference/ecs/9.5.0.ncl";

/// A standalone SDK source can reuse the value already checked by Nickel. Reopen
/// the supplied file every time, including the target of the shipped forwarding
/// module. Alternate programs still go through normal evaluation and comparison.
fn exact_source(path: &Path) -> Result<bool, Error> {
    use std::{fs::File, io::Read};

    fn bytes(path: &Path) -> Result<Vec<u8>, Error> {
        let file = File::open(path)?;
        let mut bytes = Vec::new();
        file.take(REFERENCE_SOURCE.len() as u64 + 1)
            .read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    // Only this reviewed standalone program is independent of its import directory.
    // A changed SDK reference uses the evaluator until its source is reviewed again.
    static STANDALONE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        use sha2::{Digest, Sha256};
        let digest: String = Sha256::digest(REFERENCE_SOURCE.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        digest == "e82b5c348441588db9ba62ed4fa90b00e75fd2b1ecb5ecb803f02dc843365cfe"
    });
    if !*STANDALONE {
        return Ok(false);
    }
    let path = path.canonicalize()?;
    // Apply the same import-path checks as the evaluator on its fast path.
    crate::import(&path, "ncl")?;
    let supplied = bytes(&path)?;
    if supplied == REFERENCE_SOURCE.as_bytes() {
        return Ok(true);
    }
    if supplied != format!("import \"{REFERENCE_IMPORT}\"\n").as_bytes() {
        return Ok(false);
    }
    Ok(bytes(&path.with_file_name(REFERENCE_IMPORT))
        .is_ok_and(|target| target == REFERENCE_SOURCE.as_bytes()))
}

fn embedded_reference() -> Result<&'static serde_json::Value, Error> {
    static REFERENCE: cache::EmbeddedReference = cache::EmbeddedReference::new();
    REFERENCE.get_or_try_init(|| evaluate_expression(REFERENCE_SOURCE))
}
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EcsReference {
    pub(crate) version: String,
    pub(crate) source_sha256: String,
    pub(crate) fields: BTreeMap<String, RefField>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RefField {
    pub(crate) kind: String,
    pub(crate) many: bool,
    pub(crate) values: Vec<String>,
    #[serde(default)]
    pub(crate) object_type: Option<String>,
    #[serde(default)]
    pub(crate) multi_fields: BTreeMap<String, String>,
    #[serde(default)]
    mapping: MappingParameters,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct MappingParameters {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ignore_above: Option<std::num::NonZeroU64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    index: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    doc_values: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scaling_factor: Option<std::num::NonZeroU64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    synthetic_source_keep: Option<SyntheticSourceKeep>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum SyntheticSourceKeep {
    None,
    Arrays,
    All,
}

impl EcsReference {
    /// Provenance of this SDK's immutable reference, not a file in a supplied root.
    pub(crate) fn embedded_definition_source(
        &self,
    ) -> Result<crate::validation::DefinitionSource, Error> {
        Ok(crate::validation::DefinitionSource {
            id: format!("embedded:ecspect-core/ecs/{}", self.version),
            module: "reference/ecs/9.5.0.ncl".into(),
            evaluated_sha256: crate::validation::selection::source_hash(embedded_reference()?)?,
            embedded_authority: Some(crate::validation::EmbeddedAuthority {
                package: "ecspect-core".into(),
                package_version: env!("CARGO_PKG_VERSION").into(),
                reference_version: self.version.clone(),
                source_sha256: self.source_sha256.clone(),
            }),
        })
    }

    /// Explicit upstream Elasticsearch parameters for one declared ECS field.
    /// Does not add type, multifields, dynamic templates or application constraints.
    /// These indexing options are not event validation or a complete mapping.
    ///
    /// # Errors
    /// Refuses unknown paths, implicit containers, independent multifields, or
    /// a missing/misplaced scaling factor. The pinned factors are positive integers.
    pub fn mapping_parameters(&self, path: &str) -> Result<serde_json::Value, Error> {
        let field = self.fields.get(path).ok_or_else(|| {
            invalid(format!(
                "mapping parameters need a declared ECS field: {path}"
            ))
        })?;
        if (field.kind == "scaled_float") != field.mapping.scaling_factor.is_some() {
            return Err(invalid(format!(
                "missing or misplaced ECS scaling factor: {path}"
            )));
        }
        Ok(serde_json::to_value(&field.mapping)?)
    }

    /// Definition authority for an exact event field, tied to the audit inputs.
    /// Multifields and implicit objects are not independent field declarations.
    pub(crate) fn field_provenance(
        &self,
        path: &str,
        inputs: &crate::snapshot::Snapshot,
    ) -> Result<Option<serde_json::Value>, Error> {
        let Some(field) = self.fields.get(path) else {
            return Ok(None);
        };
        let reference = "reference/ecs/9.5.0.ncl";
        let pin = inputs
            .files
            .get(reference)
            .ok_or_else(|| invalid("ECS reference missing from audit snapshot"))?;
        Ok(Some(serde_json::json!({
            "reference":reference,"reference_sha256":pin,"version":self.version,
            "source_sha256":self.source_sha256,"field":path,"type":field.kind,
            "many":field.many,"allowed_values":field.values
        })))
    }

    /// Refuse roots whose pinned reference differs from this compiled SDK.
    pub fn check_root(root: &Path) -> Result<(), Error> {
        let path = root.join("reference/ecs/9.5.0.ncl");
        if exact_source(&path)? {
            embedded_reference()?;
            return Ok(());
        }
        let supplied = evaluate(&path, None)?;
        let embedded = embedded_reference()?;
        if &supplied != embedded {
            return Err(invalid(
                "root ECS reference differs from compiled SDK; rebuild and requalify",
            ));
        }
        Ok(())
    }

    /// Load the independent pinned Nickel reference, not a proposed catalogue.
    pub fn load() -> Result<Self, Error> {
        Ok(serde_json::from_value(embedded_reference()?.clone())?)
    }

    /// Exact native path/type lookup, including derived Elasticsearch multifields.
    /// A multifield is not an independently supplied event field.
    pub fn field_type(&self, path: &str) -> Option<&str> {
        if let Some(field) = self.fields.get(path) {
            return Some(&field.kind);
        }
        let (parent, _) = path.rsplit_once('.')?;
        self.fields
            .get(parent)?
            .multi_fields
            .get(path)
            .map(String::as_str)
    }

    /// Mandatory native type check usable independently of publication support.
    /// Custom extension policy and class invariants are separate checks.
    pub fn check_types(&self, types: &BTreeMap<String, String>) -> Result<(), Error> {
        if types.is_empty() {
            return Err(invalid("at least one native ECS field is required"));
        }
        for (path, kind) in types {
            let prefix = format!("{path}.");
            let expected = self
                .field_type(path)
                .or_else(|| {
                    self.fields
                        .range(prefix.clone()..)
                        .next()
                        .filter(|(name, _)| name.starts_with(&prefix))
                        .map(|_| "object")
                })
                .ok_or_else(|| invalid(format!("unknown ECS field: {path}")))?;
            if kind != expected {
                return Err(invalid(format!(
                    "ECS type mismatch: {path}: expected {expected}, got {kind}"
                )));
            }
        }
        Ok(())
    }
}

/// One native path; multifields describe mappings, not independently writable event data.
pub struct NativePath<'a> {
    kind: &'a str,
    origin: Origin,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Declared,
    Multifield,
    ImplicitContainer,
}
impl NativePath<'_> {
    pub fn kind(&self) -> &str {
        self.kind
    }
    pub fn is_multifield(&self) -> bool {
        self.origin == Origin::Multifield
    }
    pub fn is_implicit_container(&self) -> bool {
        self.origin == Origin::ImplicitContainer
    }
    pub fn is_event_field(&self) -> bool {
        self.origin != Origin::Multifield
    }
}
impl EcsReference {
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn source_sha256(&self) -> &str {
        &self.source_sha256
    }
    pub fn paths(&self) -> BTreeMap<&str, NativePath<'_>> {
        let mut paths: BTreeMap<_, _> = self
            .fields
            .iter()
            .map(|(path, field)| {
                (
                    path.as_str(),
                    NativePath {
                        kind: &field.kind,
                        origin: Origin::Declared,
                    },
                )
            })
            .collect();
        for (path, field) in &self.fields {
            for (multi, kind) in &field.multi_fields {
                paths.insert(
                    multi.as_str(),
                    NativePath {
                        kind,
                        origin: Origin::Multifield,
                    },
                );
            }
            let mut parent = path.as_str();
            while let Some((prefix, _)) = parent.rsplit_once('.') {
                paths.entry(prefix).or_insert(NativePath {
                    kind: "object",
                    origin: Origin::ImplicitContainer,
                });
                parent = prefix;
            }
        }
        paths
    }
}
