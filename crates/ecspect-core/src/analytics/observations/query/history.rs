//! Integrity/predicate checking only. A caller must separately establish that
//! expected_id came from trusted admission, not from the candidate itself.
use super::{CheckedOperation, Lookup, PreparationPlan, QueryError};
use crate::{
    observables::extract::ExtractedAtom,
    raw_document::{RawDocument, RawNode},
};
use std::cmp::Ordering;

fn text<'a>(node: RawNode<'a>, name: &str) -> Result<&'a str, QueryError> {
    node.get(name)
        .and_then(RawNode::string)
        .ok_or(QueryError::Invalid("historical string field absent"))
}
impl Lookup<'_, '_> {
    /// Recompute all predicates from original values, not stored search indexes.
    /// This checks an expected content identity but does not authenticate its
    /// source, prove publication or establish completeness of a search window.
    /// # Errors
    /// Refuses oversized/altered records, missing fields, changed preparation
    /// metadata, invalid native values and foreign plans. A valid nonmatch is false.
    pub fn check_candidate(
        &self,
        plan: &PreparationPlan<'_>,
        expected_id: &str,
        bytes: &[u8],
    ) -> Result<bool, QueryError> {
        if self.preparation != plan.fingerprint() {
            return Err(QueryError::PreparationMismatch);
        }
        if bytes.len() > super::super::MAX_RECORD_BYTES {
            return Err(QueryError::Limit("historical record bytes"));
        }
        if super::super::hash(bytes) != expected_id {
            return Err(QueryError::Invalid("historical content identity differs"));
        }
        let document = RawDocument::parse(bytes).map_err(QueryError::Document)?;
        let root = document.root();
        for (name, expected) in [
            ("format", super::super::FORMAT),
            ("preparation_sha256", plan.fingerprint()),
            ("registry_sha256", plan.registry.fingerprint()),
            ("descriptor_sha256", plan.descriptor.fingerprint()),
            ("selection", plan.selection),
        ] {
            if text(root, name)? != expected {
                return Err(QueryError::PreparationMismatch);
            }
        }
        let source = root
            .get("source")
            .ok_or(QueryError::Invalid("historical source absent"))?;
        if text(source, "tenant")? != self.tenant || text(source, "producer")? != self.producer {
            return Ok(false);
        }
        let occurrence = root
            .get("occurrence")
            .ok_or(QueryError::Invalid("historical occurrence absent"))?;
        if text(occurrence, "name")? != self.definition {
            return Ok(false);
        }
        let alternative = occurrence
            .get("alternative")
            .and_then(RawNode::number)
            .and_then(|n| n.as_u64())
            .and_then(|n| usize::try_from(n).ok())
            .ok_or(QueryError::Invalid("historical alternative absent"))?;
        let Some(kinds) = self.alternatives.get(&alternative) else {
            return Ok(false);
        };
        for (predicate, kind) in self.predicates.iter().zip(kinds) {
            let collection = match predicate.scope {
                super::MemberScope::Component => "components",
                super::MemberScope::Context => "context",
            };
            let fields = occurrence
                .get(collection)
                .ok_or(QueryError::Invalid("historical member collection absent"))?;
            let Some(atoms) = fields.get(predicate.name) else {
                return Ok(false);
            };
            let atoms = atoms
                .items()
                .ok_or(QueryError::Invalid("historical member list required"))?;
            let plan = self
                .values
                .get(kind)
                .ok_or(QueryError::Invalid("compiled value plan absent"))?;
            let operation = predicate
                .by_kind
                .get(kind)
                .ok_or(QueryError::Invalid("compiled predicate absent"))?;
            let mut matched = false;
            for atom in atoms {
                let atom = ExtractedAtom::Original(
                    atom.get("value")
                        .ok_or(QueryError::Invalid("historical value absent"))?,
                );
                let value = plan.check(&atom)?;
                let accepts = match operation {
                    CheckedOperation::Equal(key) => value.comparison_key()? == *key,
                    CheckedOperation::Wildcard(pattern) => {
                        atom.string().is_some_and(|s| pattern.is_match(s))
                    }
                    CheckedOperation::Range { lower, upper } => {
                        let above = match lower {
                            None => true,
                            Some((bound, inclusive)) => {
                                let order = value.compare(bound)?;
                                order == Ordering::Greater
                                    || (*inclusive && order == Ordering::Equal)
                            }
                        };
                        let below = match upper {
                            None => true,
                            Some((bound, inclusive)) => {
                                let order = value.compare(bound)?;
                                order == Ordering::Less || (*inclusive && order == Ordering::Equal)
                            }
                        };
                        above && below
                    }
                };
                if accepts {
                    matched = true;
                    break;
                }
            }
            if !matched {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
