use super::*;
use serde::Deserialize;

pub(super) const RESOURCES: usize = 4096;
const EDGES: usize = 16_384;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Spec {
    pub format_version: u32,
    pub id: String,
    pub composition_sha256: String,
    pub source_receipt_sha256: String,
    pub scope: CleanupScope,
    pub coverage: Vec<CleanupCoverage>,
    pub resources: Vec<CleanupResource>,
    pub candidates: Vec<String>,
}
pub(super) fn name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}
fn detail(value: &str, limit: usize) -> bool {
    !value.trim().is_empty() && value.len() <= limit
}
impl Spec {
    pub(super) fn check(&self) -> Result<(), Error> {
        if self.format_version != 1
            || !name(&self.id)
            || !super::super::contract::sha(&self.composition_sha256)
            || !super::super::contract::sha(&self.source_receipt_sha256)
            || !name(&self.scope.id)
            || !name(&self.scope.generation)
            || !detail(&self.scope.decision.by, 512)
            || !detail(&self.scope.decision.reason, 4096)
        {
            return Err(invalid("invalid cleanup identity or scope decision"));
        }
        if self.resources.is_empty() || self.resources.len() > RESOURCES {
            return Err(invalid("cleanup resource count must be 1..4096"));
        }
        if self.candidates.is_empty() || self.candidates.len() > RESOURCES {
            return Err(invalid("cleanup candidate count must be 1..4096"));
        }
        let mut kinds = BTreeSet::new();
        if self.coverage.len() > CleanupKind::ALL.len()
            || self
                .coverage
                .iter()
                .any(|c| !kinds.insert(c.kind) || !detail(&c.detail, 4096))
        {
            return Err(invalid("invalid or duplicate cleanup coverage declaration"));
        }
        let mut ids = BTreeSet::new();
        for resource in &self.resources {
            if !name(&resource.id)
                || !ids.insert(resource.id.as_str())
                || !super::super::contract::sha(&resource.sha256)
            {
                return Err(invalid("invalid or duplicate cleanup resource identity"));
            }
            if let CleanupRetention::Protected { reason } = &resource.retention
                && !detail(reason, 4096)
            {
                return Err(invalid("cleanup protection needs a bounded reason"));
            }
        }
        let mut candidates = BTreeSet::new();
        if self
            .candidates
            .iter()
            .any(|id| !ids.contains(id.as_str()) || !candidates.insert(id))
        {
            return Err(invalid("unknown or duplicate cleanup candidate"));
        }
        let mut count = 0_usize;
        for resource in &self.resources {
            if resource.references.len() > EDGES.saturating_sub(count) {
                return Err(invalid("cleanup edge budget exceeded"));
            }
            count += resource.references.len();
            let mut targets = BTreeSet::new();
            if resource.references.iter().any(|r| {
                !ids.contains(r.target.as_str())
                    || !targets.insert(&r.target)
                    || !detail(&r.reason, 4096)
            }) {
                return Err(invalid(
                    "unknown, duplicate or unjustified cleanup reference",
                ));
            }
        }
        Ok(())
    }
}
