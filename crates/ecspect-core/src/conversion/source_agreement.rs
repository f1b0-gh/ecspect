//! Authored equality of coexisting source text, within one selected occurrence.
use super::source_text;
use crate::{
    Error,
    raw_document::{Kind, RawNode},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// Literal paths relative to one selected source object. Missing values stay
/// absent; supplied values must be text and agree exactly when both are present.
/// This is a declared condition, never an inference from a deprecation notice.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceTextAgreement {
    pub left: Vec<String>,
    pub right: Vec<String>,
}

pub(super) struct Plan {
    pairs: Vec<SourceTextAgreement>,
}

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}

fn check_path(reference: &Value, owner: &str, path: &[String]) -> Result<(), Error> {
    if path.is_empty()
        || path.len() > 8
        || path.iter().any(|name| {
            name.is_empty()
                || name.len() > 128
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        })
    {
        return Err(invalid("source text agreement path outside bounds"));
    }
    let mut attributes = &reference["objects"][owner]["attributes"];
    for (position, name) in path.iter().enumerate() {
        let attribute = &attributes[name];
        if position + 1 == path.len() {
            if !source_text::scalar(reference, attribute) {
                return Err(invalid(
                    "source agreement leaf requires declared scalar text",
                ));
            }
        } else {
            if attribute["type"] != "object_t"
                || !matches!(attribute.get("is_array"), None | Some(Value::Bool(false)))
                || attribute.get("enum").is_some()
                || !matches!(
                    attribute["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                )
            {
                return Err(invalid(
                    "source agreement intermediate requires a scalar object",
                ));
            }
            let child = attribute["object_type"]
                .as_str()
                .ok_or_else(|| invalid("source agreement object type missing"))?;
            attributes = &reference["objects"][child]["attributes"];
            if !attributes.is_object() {
                return Err(invalid("source agreement object type unresolved"));
            }
        }
    }
    Ok(())
}

fn read<'a>(mut node: RawNode<'a>, path: &[String]) -> Result<Option<&'a str>, Error> {
    for (position, name) in path.iter().enumerate() {
        if node.kind() != Kind::Object {
            return Err(invalid("source agreement intermediate is not an object"));
        }
        let Some(value) = node.get(name) else {
            return Ok(None);
        };
        if position + 1 == path.len() {
            return value
                .string()
                .map(Some)
                .ok_or_else(|| invalid("source agreement value is not text"));
        }
        node = value;
    }
    Err(invalid("source agreement path is empty"))
}

impl Plan {
    pub(super) fn compile(
        reference: &Value,
        owner: &str,
        pairs: &[SourceTextAgreement],
    ) -> Result<Self, Error> {
        if pairs.len() > 8 {
            return Err(invalid("source text agreement count outside bounds"));
        }
        let mut seen = BTreeSet::new();
        for pair in pairs {
            check_path(reference, owner, &pair.left)?;
            check_path(reference, owner, &pair.right)?;
            let key = if pair.left < pair.right {
                (&pair.left, &pair.right)
            } else {
                (&pair.right, &pair.left)
            };
            if pair.left == pair.right || !seen.insert(key) {
                return Err(invalid(
                    "source text agreement paths are identical or duplicated",
                ));
            }
        }
        Ok(Self {
            pairs: pairs.to_vec(),
        })
    }

    pub(super) fn validate(&self, owner: RawNode<'_>) -> Result<(), Error> {
        for pair in &self.pairs {
            // Read both sides even when one is absent: supplied malformed values
            // must not disappear behind short-circuit equality checks.
            let left = read(owner, &pair.left)?;
            let right = read(owner, &pair.right)?;
            if let (Some(left), Some(right)) = (left, right)
                && left != right
            {
                return Err(invalid("coexisting source texts disagree"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "source_agreement_tests.rs"]
mod tests;
