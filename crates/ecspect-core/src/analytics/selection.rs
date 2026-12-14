//! Explicit field selection from admitted native shapes, without JSON Schema.
//!
//! This is a storage projection description, not event validation or a codec.
//! Keep the complete DatasetPlan and descriptor: branch conditions, requiredness,
//! semantic evidence and publication identity are not inferred from this view.
use crate::{
    Error,
    raw_document::KeyBoundary,
    validation::{MappingField, MappingShape},
};
use std::collections::{BTreeMap, BTreeSet};

/// Exact property paths and complete structural subtrees. No array indices.
/// Roots must be nonempty, unique and nonoverlapping. No implicit mandatory
/// fields are inserted: the destination must explicitly select its identity fields.
#[derive(Debug, Clone, Default)]
pub struct FieldSelection {
    pub fields: Vec<String>,
    pub subtrees: Vec<String>,
}

/// Borrowed admitted fields, including any declared structural ancestors.
/// Array parents remain arrays; literal dictionaries and opaque values are atomic.
pub struct SelectedFields<'a> {
    roots: Vec<String>,
    fields: BTreeMap<&'a str, &'a MappingField>,
}

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
fn atomic(field: &MappingField) -> bool {
    matches!(
        field.boundary(),
        KeyBoundary::Dictionary | KeyBoundary::Opaque
    )
}
fn atomic_ancestor<'a>(path: &str, shape: &'a MappingShape) -> Option<(&'a str, &'a MappingField)> {
    path.match_indices('.').find_map(|(at, _)| {
        shape
            .fields()
            .get_key_value(&path[..at])
            .filter(|(_, field)| atomic(field))
            .map(|(key, field)| (key.as_str(), field))
    })
}
fn covered(path: &str, subtrees: &BTreeSet<&str>) -> bool {
    subtrees.contains(path)
        || path
            .match_indices('.')
            .any(|(at, _)| subtrees.contains(&path[..at]))
}

impl<'a> SelectedFields<'a> {
    /// Select at most 4096 roots (the previous selector's limit), within the
    /// native shape's 64-level and 4-MiB path budgets. Does not modify the plan.
    /// A literal constraint without an admitted atomic owner cannot invent one.
    pub fn compile(shape: &'a MappingShape, selection: &FieldSelection) -> Result<Self, Error> {
        let count = selection
            .fields
            .len()
            .saturating_add(selection.subtrees.len());
        if count == 0 || count > 4096 {
            return Err(invalid("explicit selection requires 1..4096 roots"));
        }
        let mut bytes = 0usize;
        let mut roots = BTreeSet::new();
        for path in selection.fields.iter().chain(&selection.subtrees) {
            bytes = bytes.saturating_add(path.len());
            if bytes > 4 * 1024 * 1024 {
                return Err(invalid("selection path byte budget exceeded"));
            }
            if path.split('.').take(65).count() > 64
                || path
                    .split('.')
                    .any(|part| part.is_empty() || part.bytes().all(|b| b.is_ascii_digit()))
            {
                return Err(invalid(
                    "selection requires property paths within 64 levels, without indices",
                ));
            }
            if !roots.insert(path.as_str()) {
                return Err(invalid(format!("{path}: duplicate selection root")));
            }
        }
        for path in &roots {
            if path
                .match_indices('.')
                .any(|(at, _)| roots.contains(&path[..at]))
            {
                return Err(invalid(format!("{path}: overlapping selection roots")));
            }
            if atomic_ancestor(path, shape).is_some() {
                return Err(invalid(format!(
                    "{path}: select the complete dictionary or opaque owner"
                )));
            }
        }
        for path in &selection.fields {
            let field = shape
                .fields()
                .get(path)
                .ok_or_else(|| invalid(format!("{path}: unknown selected field")))?;
            if field.has_literal_parent() {
                return Err(invalid(format!(
                    "{path}: literal member requires its complete owner"
                )));
            }
            if field.boundary() == KeyBoundary::Structural {
                return Err(invalid(format!(
                    "{path}: structural object requires subtree selection"
                )));
            }
        }
        for path in &selection.subtrees {
            if let Some(field) = shape.fields().get(path) {
                if field.boundary() != KeyBoundary::Structural || field.has_literal_parent() {
                    return Err(invalid(format!("{path}: subtree root must be structural")));
                }
            } else {
                let prefix = format!("{path}.");
                if !shape
                    .fields()
                    .range(prefix.clone()..)
                    .next()
                    .is_some_and(|(key, _)| key.starts_with(&prefix))
                {
                    return Err(invalid(format!("{path}: unknown selected subtree")));
                }
            }
        }
        let leaves: BTreeSet<_> = selection.fields.iter().map(String::as_str).collect();
        let subtrees: BTreeSet<_> = selection.subtrees.iter().map(String::as_str).collect();
        let mut fields = BTreeMap::new();
        for (path, field) in shape.fields() {
            if !leaves.contains(path.as_str()) && !covered(path, &subtrees) {
                continue;
            }
            if atomic_ancestor(path, shape).is_some() {
                // The selected owner carries its entire value. Literal member
                // constraints remain in the full plan, not separate columns.
                continue;
            }
            if field.has_literal_parent() {
                return Err(invalid(format!(
                    "{path}: atomic storage owner is absent from the admitted shape"
                )));
            }
            fields.insert(path.as_str(), field);
            for (at, _) in path.match_indices('.') {
                if let Some((key, parent)) = shape.fields().get_key_value(&path[..at]) {
                    if parent.boundary() != KeyBoundary::Structural {
                        return Err(invalid(format!("{path}: incompatible declared parent")));
                    }
                    fields.insert(key.as_str(), parent);
                }
            }
        }
        Ok(Self {
            roots: roots.into_iter().map(str::to_owned).collect(),
            fields,
        })
    }

    pub fn fields(&self) -> &BTreeMap<&'a str, &'a MappingField> {
        &self.fields
    }
    pub fn roots(&self) -> &[String] {
        &self.roots
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
