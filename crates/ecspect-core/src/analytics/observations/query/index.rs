//! Bounded immutable projection of an admitted lookup for physical indexes.
use super::{CheckedOperation, Lookup, QueryError, charge};
use crate::analytics::observations::{typed::MemberScope, values::ValueError};
use std::collections::BTreeMap;

/// Keys are compared only within the corresponding native kind. Regex strings
/// represent the admitted glob, not arbitrary user-supplied regex syntax.
pub enum IndexedOperation {
    Equal(String),
    Range {
        lower: Option<(String, bool)>,
        upper: Option<(String, bool)>,
    },
    Glob(String),
}
pub struct IndexedPredicate {
    scope: MemberScope,
    name: String,
    by_kind: BTreeMap<&'static str, IndexedOperation>,
}
impl IndexedPredicate {
    pub fn scope(&self) -> MemberScope {
        self.scope
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn operation(&self, kind: &str) -> Option<&IndexedOperation> {
        self.by_kind.get(kind)
    }
}
/// Construction requires Lookup admission. This projection does not authorize a
/// query, admit stored records, or promise equivalence of an unqualified engine.
pub struct IndexedLookup {
    preparation: String,
    tenant: String,
    producer: String,
    definition: String,
    predicates: Vec<IndexedPredicate>,
    alternatives: BTreeMap<usize, Vec<&'static str>>,
}
impl IndexedLookup {
    pub fn preparation(&self) -> &str {
        &self.preparation
    }
    pub fn tenant(&self) -> &str {
        &self.tenant
    }
    pub fn producer(&self) -> &str {
        &self.producer
    }
    pub fn definition(&self) -> &str {
        &self.definition
    }
    pub fn predicates(&self) -> &[IndexedPredicate] {
        &self.predicates
    }
    pub fn alternatives(&self) -> &BTreeMap<usize, Vec<&'static str>> {
        &self.alternatives
    }
}

impl Lookup<'_, '_> {
    /// Compile exact keys and the anchored dot-all regex form of admitted globs.
    /// Shared kind operations are copied once per predicate, not per alternative.
    ///
    /// # Errors
    /// Refuses unsupported order keys or more than 1 MiB of charged logical
    /// projection data. Temporary key generation is separate working memory.
    pub fn indexed(&self) -> Result<IndexedLookup, QueryError> {
        let mut remaining = super::MAX_QUERY_BYTES;
        for value in [&self.tenant, &self.producer, &self.definition] {
            charge(&mut remaining, value.len())?;
        }
        charge(&mut remaining, self.preparation.len())?;
        let mut predicates = Vec::new();
        for predicate in &self.predicates {
            charge(&mut remaining, 128 + predicate.name.len())?;
            let mut by_kind = BTreeMap::new();
            for (&kind, operation) in &predicate.by_kind {
                charge(&mut remaining, 64 + kind.len())?;
                let indexed = match operation {
                    CheckedOperation::Equal(bytes) => {
                        charge(&mut remaining, bytes.len())?;
                        IndexedOperation::Equal(
                            String::from_utf8(bytes.clone()).map_err(ValueError::Utf8)?,
                        )
                    }
                    CheckedOperation::Range { lower, upper } => {
                        let mut convert=|bound: &Option<(super::CheckedValue<'_>,bool)>| -> Result<_,QueryError> {
                            match bound {
                                None => Ok(None),
                                Some((value,inclusive)) => {
                                    let key=value.order_key()?.ok_or(QueryError::Invalid("ordered index required"))?;
                                    charge(&mut remaining,key.len()+1)?;Ok(Some((key,*inclusive)))
                                }
                            }
                        };
                        IndexedOperation::Range {
                            lower: convert(lower)?,
                            upper: convert(upper)?,
                        }
                    }
                    CheckedOperation::Wildcard(regex) => {
                        charge(&mut remaining, regex.as_str().len() + 4)?;
                        // RegexBuilder's dot_matches_new_line flag is not part of
                        // Regex::as_str. Encode it explicitly for backend parity.
                        IndexedOperation::Glob(format!("(?s){}", regex.as_str()))
                    }
                };
                by_kind.insert(kind, indexed);
            }
            predicates.push(IndexedPredicate {
                scope: predicate.scope,
                name: predicate.name.into(),
                by_kind,
            });
        }
        for kinds in self.alternatives.values() {
            charge(&mut remaining, 32 + kinds.len() * 16)?;
        }
        Ok(IndexedLookup {
            preparation: self.preparation.into(),
            tenant: self.tenant.clone(),
            producer: self.producer.clone(),
            definition: self.definition.clone(),
            predicates,
            alternatives: self.alternatives.clone(),
        })
    }
}
