//! Optional native documentation, loaded independently of event validation plans.
//! Nickel is trusted authoring input. Examples and annotations are not constraints.
use crate::{Error, ecs::EcsReference, evaluate_expression};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    format_version: u32,
    ecs_version: String,
    source_sha256: String,
    texts: Vec<String>,
    fields: BTreeMap<String, Field>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Field {
    kind: String,
    description: usize,
    short: usize,
    annotations: BTreeMap<String, Value>,
}

pub struct NativeDocumentation {
    source: Source,
    nickel_sha256: String,
}

/// Borrowed native definition with explicit upstream and local document identity.
/// This describes a field, not evidence that any source log justifies using it.
#[derive(Serialize)]
pub struct FieldDocumentation<'a> {
    pub path: &'a str,
    pub kind: &'a str,
    pub description: &'a str,
    pub short: &'a str,
    pub annotations: &'a BTreeMap<String, Value>,
    pub ecs_version: &'a str,
    pub source_sha256: &'a str,
    pub nickel_sha256: &'a str,
}

impl NativeDocumentation {
    /// Load the optional, self-contained Nickel document table on demand.
    /// Reject incomplete coverage, invalid text references and source/type drift.
    /// The content hash identifies the exact local Nickel bytes evaluated; the
    /// upstream hash is provenance, not a signature on local authoring changes.
    pub fn load(root: &Path) -> Result<Self, Error> {
        let source = fs::read_to_string(root.join("reference/ecs/9.5.0-documentation.ncl"))?;
        let nickel_sha256 = Sha256::digest(source.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let value = evaluate_expression(&source)?;
        Self::admit(
            serde_json::from_value(value)?,
            &EcsReference::load()?,
            nickel_sha256,
        )
    }

    fn admit(
        source: Source,
        reference: &EcsReference,
        nickel_sha256: String,
    ) -> Result<Self, Error> {
        if source.format_version != 1
            || source.ecs_version != reference.version()
            || source.source_sha256 != reference.source_sha256()
        {
            return Err(Error::Invalid(
                "documentation provenance/version mismatch".into(),
            ));
        }
        if source.fields.len() != reference.fields.len() {
            return Err(Error::Invalid(
                "incomplete native documentation coverage".into(),
            ));
        }
        for (path, field) in &source.fields {
            if !reference
                .fields
                .get(path)
                .is_some_and(|native| native.kind == field.kind)
            {
                return Err(Error::Invalid(format!(
                    "documentation field/type mismatch: {path}"
                )));
            }
            for index in [field.description, field.short] {
                if !source
                    .texts
                    .get(index)
                    .is_some_and(|s| !s.trim().is_empty())
                {
                    return Err(Error::Invalid(format!(
                        "missing documentation text: {path}"
                    )));
                }
            }
        }
        Ok(Self {
            source,
            nickel_sha256,
        })
    }

    pub fn len(&self) -> usize {
        self.source.fields.len()
    }
    pub fn is_empty(&self) -> bool {
        self.source.fields.is_empty()
    }
    /// Declared native field paths only; multifields are not source event fields.
    pub fn fields(&self) -> impl Iterator<Item = &str> {
        self.source.fields.keys().map(String::as_str)
    }
    pub fn get(&self, path: &str) -> Option<FieldDocumentation<'_>> {
        let (path, field) = self.source.fields.get_key_value(path)?;
        Some(FieldDocumentation {
            path,
            kind: &field.kind,
            description: self.source.texts.get(field.description)?,
            short: self.source.texts.get(field.short)?,
            annotations: &field.annotations,
            ecs_version: &self.source.ecs_version,
            source_sha256: &self.source.source_sha256,
            nickel_sha256: &self.nickel_sha256,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_documentation_cannot_masquerade_as_the_native_reference() -> Result<(), Error> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let value = crate::evaluate(&root.join("reference/ecs/9.5.0-documentation.ncl"), None)?;
        let reference = EcsReference::load()?;
        let cases = [
            ("/ecs_version", Value::from("wrong")),
            ("/source_sha256", Value::from("wrong")),
            ("/format_version", Value::from(99)),
            ("/fields/process.exit_code/kind", Value::from("keyword")),
            (
                "/fields/process.exit_code/description",
                Value::from(1_000_000),
            ),
            ("/fields/process.exit_code/short", Value::from(1_000_000)),
        ];
        for (pointer, replacement) in cases {
            let mut changed = value.clone();
            *changed
                .pointer_mut(pointer)
                .ok_or_else(|| Error::Invalid("test pointer missing".into()))? = replacement;
            assert!(
                NativeDocumentation::admit(
                    serde_json::from_value(changed)?,
                    &reference,
                    "local hash".into()
                )
                .is_err(),
                "{pointer}"
            );
        }
        let mut missing: Source = serde_json::from_value(value)?;
        missing.fields.remove("process.exit_code");
        assert!(NativeDocumentation::admit(missing, &reference, "local hash".into()).is_err());
        Ok(())
    }
}
