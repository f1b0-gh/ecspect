use super::{Operation, Refusal, SemanticDecision};
use crate::{
    Error,
    packages::{contract::sha, invalid},
};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Spec {
    pub format_version: u32,
    pub id: String,
    pub source: Binding,
    pub target: Binding,
    pub decision: SemanticDecision,
    pub rules: Vec<Rule>,
    pub examples: Vec<Example>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Binding {
    pub dataset_sha256: String,
    pub selection: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rule {
    pub package: String,
    pub field: String,
    pub operation: Operation,
}
#[derive(Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Example {
    Converted {
        id: String,
        raw: String,
        expected: String,
    },
    Refused {
        id: String,
        raw: String,
        reason: Refusal,
    },
}
impl Example {
    pub fn id(&self) -> &str {
        match self {
            Self::Converted { id, .. } | Self::Refused { id, .. } => id,
        }
    }
}
fn name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
}
impl Spec {
    pub fn check(&self) -> Result<(), Error> {
        let mut rules = BTreeSet::new();
        let mut examples = BTreeSet::new();
        if self.format_version != 1
            || !name(&self.id)
            || !sha(&self.source.dataset_sha256)
            || !sha(&self.target.dataset_sha256)
            || !name(&self.source.selection)
            || !name(&self.target.selection)
            || self.decision.by.trim().is_empty()
            || self.decision.by.len() > 512
            || self.decision.reason.trim().is_empty()
            || self.decision.reason.len() > 4096
            || self.rules.is_empty()
            || self.rules.len() > 64
            || self.examples.is_empty()
            || self.examples.len() > 64
            || self
                .rules
                .iter()
                .any(|r| !rules.insert((&r.package, &r.field)))
            || self
                .examples
                .iter()
                .any(|e| !name(e.id()) || !examples.insert(e.id()))
        {
            return Err(invalid(
                "invalid transition metadata, bindings, rules or examples",
            ));
        }
        Ok(())
    }
}
