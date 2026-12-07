//! Content-bound declared retention graph. Eligibility is scoped to authored
//! inventory claims; it never authorizes physical deletion or schema retirement.
mod contract;
use super::{Composition, SemanticDecision, capture, files, invalid};
use crate::Error;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Caller-owned bytes. No implicit serialization or debug exposure of payloads.
pub struct CleanupArtifact<'a> {
    pub id: &'a str,
    pub bytes: &'a [u8],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupKind {
    RawInput,
    NormalizedOutput,
    ConversionReport,
    Correspondence,
    Descriptor,
    Manifest,
    Snapshot,
    Transition,
    CatalogueSource,
}
impl CleanupKind {
    const ALL: [Self; 9] = [
        Self::RawInput,
        Self::NormalizedOutput,
        Self::ConversionReport,
        Self::Correspondence,
        Self::Descriptor,
        Self::Manifest,
        Self::Snapshot,
        Self::Transition,
        Self::CatalogueSource,
    ];
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverageState {
    DeclaredComplete,
    Incomplete,
    Unknown,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CleanupScope {
    pub id: String,
    pub generation: String,
    pub decision: SemanticDecision,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CleanupCoverage {
    pub kind: CleanupKind,
    pub state: CoverageState,
    pub detail: String,
}
#[derive(Debug, Serialize)]
pub struct CoverageGap {
    pub kind: CleanupKind,
    /// None means no coverage declaration was supplied, never an empty scope.
    pub state: Option<CoverageState>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum CleanupRetention {
    Ordinary {},
    Protected { reason: String },
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CleanupReference {
    pub target: String,
    pub reason: String,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CleanupResource {
    pub id: String,
    pub kind: CleanupKind,
    pub sha256: String,
    pub retention: CleanupRetention,
    pub references: Vec<CleanupReference>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupDecision {
    Retained,
    Referenced,
    Refused,
    EligibleInDeclaredScope,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RetentionCause {
    NotRequested,
    ProtectedDeclaration,
    CompositionReplay,
}
#[derive(Debug, Serialize)]
pub struct CleanupFinding {
    pub resource: CleanupResource,
    pub requested: bool,
    pub decision: CleanupDecision,
    pub causes: Vec<RetentionCause>,
    pub root: Option<String>,
    /// One breadth-first predecessor, not a potentially quadratic full path.
    pub retained_by: Option<String>,
}
#[derive(Debug, Serialize)]
pub struct CleanupReport {
    pub format_version: u32,
    pub id: String,
    pub nickel_sha256: String,
    pub composition_sha256: String,
    pub source_receipt_sha256: String,
    pub scope: CleanupScope,
    pub coverage: Vec<CleanupCoverage>,
    pub coverage_gaps: Vec<CoverageGap>,
    pub findings: BTreeMap<String, CleanupFinding>,
    /// Always false. An external store must establish live scope/physical identity.
    pub deletion_authorized: bool,
}
pub struct CleanupPlan {
    nickel: Vec<u8>,
    report: CleanupReport,
}
impl CleanupPlan {
    /// Verify a bounded authored inventory against supplied bytes and a verified
    /// composition. References and external completeness are declarations, not
    /// inferred facts about opaque payloads or a live storage service.
    /// No I/O, deletion, per-event parsing or publication is performed.
    ///
    /// # Errors
    /// Refuses unsupported metadata, changed composition/bytes, nonclosed or
    /// ambiguous inputs and resource budgets. Nickel is trusted local code and
    /// is not executed inside a CPU/memory sandbox.
    pub fn compile(
        composition: &Composition,
        nickel: &[u8],
        artifacts: &[CleanupArtifact<'_>],
    ) -> Result<Self, Error> {
        if nickel.len() > files::METADATA_BYTES {
            return Err(invalid("cleanup Nickel byte limit exceeded"));
        }
        if artifacts.len() > contract::RESOURCES {
            return Err(invalid("cleanup artifact count exceeded"));
        }
        let mut total = 0_usize;
        for artifact in artifacts {
            if !contract::name(artifact.id) {
                return Err(invalid("invalid cleanup artifact identity"));
            }
            if artifact.bytes.len() > files::FILE_BYTES
                || artifact.bytes.len() > files::TOTAL_BYTES.saturating_sub(total)
            {
                return Err(invalid("cleanup artifact byte budget exceeded"));
            }
            total += artifact.bytes.len();
        }
        let mut spec: contract::Spec = capture::metadata(nickel)
            .map_err(|_| invalid("invalid standalone Nickel cleanup metadata"))?;
        spec.check()?;
        let fingerprint = composition.fingerprint()?;
        if spec.composition_sha256 != fingerprint {
            return Err(invalid("cleanup composition fingerprint differs"));
        }
        if spec.source_receipt_sha256 != composition.source_receipt_fingerprint() {
            return Err(invalid("cleanup source receipt fingerprint differs"));
        }
        if artifacts.len() != spec.resources.len() {
            return Err(invalid("cleanup artifact inventory differs"));
        }
        let mut inputs = BTreeMap::new();
        for artifact in artifacts {
            if inputs.insert(artifact.id, artifact.bytes).is_some() {
                return Err(invalid("duplicate cleanup artifact"));
            }
        }
        for resource in &spec.resources {
            let bytes = inputs
                .get(resource.id.as_str())
                .ok_or_else(|| invalid("missing cleanup artifact"))?;
            if files::hash(bytes) != resource.sha256 {
                return Err(invalid("cleanup artifact digest differs"));
            }
        }
        spec.resources.sort_by(|a, b| a.id.cmp(&b.id));
        for resource in &mut spec.resources {
            resource.references.sort_by(|a, b| a.target.cmp(&b.target));
        }
        spec.coverage.sort_by_key(|c| c.kind);
        let coverage_gaps = CleanupKind::ALL
            .into_iter()
            .filter_map(|kind| {
                let state = spec
                    .coverage
                    .iter()
                    .find(|c| c.kind == kind)
                    .map(|c| c.state);
                (state != Some(CoverageState::DeclaredComplete))
                    .then_some(CoverageGap { kind, state })
            })
            .collect::<Vec<_>>();
        let protected: BTreeSet<&str> = composition
            .receipt
            .base
            .files
            .values()
            .chain(composition.receipt.outputs.files.values())
            .map(String::as_str)
            .chain(
                composition
                    .packages()
                    .iter()
                    .map(|p| p.manifest_sha256.as_str()),
            )
            .chain([
                fingerprint.as_str(),
                composition.source_receipt_fingerprint(),
                composition.base_fingerprint(),
            ])
            .collect();
        let candidates: BTreeSet<&str> = spec.candidates.iter().map(String::as_str).collect();
        let by_id: BTreeMap<&str, usize> = spec
            .resources
            .iter()
            .enumerate()
            .map(|(i, r)| (r.id.as_str(), i))
            .collect();
        let mut causes = Vec::with_capacity(spec.resources.len());
        let mut roots = vec![None; spec.resources.len()];
        let mut parents = vec![None; spec.resources.len()];
        let mut queue = VecDeque::new();
        for (i, resource) in spec.resources.iter().enumerate() {
            let mut reasons = Vec::new();
            if !candidates.contains(resource.id.as_str()) {
                reasons.push(RetentionCause::NotRequested);
            }
            if matches!(resource.retention, CleanupRetention::Protected { .. }) {
                reasons.push(RetentionCause::ProtectedDeclaration);
            }
            if protected.contains(resource.sha256.as_str()) {
                reasons.push(RetentionCause::CompositionReplay);
            }
            if !reasons.is_empty() {
                roots[i] = Some(i);
                queue.push_back(i);
            }
            causes.push(reasons);
        }
        while let Some(i) = queue.pop_front() {
            for reference in &spec.resources[i].references {
                let &target = by_id
                    .get(reference.target.as_str())
                    .ok_or_else(|| invalid("cleanup reference index missing"))?;
                if roots[target].is_none() {
                    roots[target] = roots[i];
                    parents[target] = Some(i);
                    queue.push_back(target);
                }
            }
        }
        let decisions = spec
            .resources
            .iter()
            .enumerate()
            .map(|(i, resource)| {
                let decision = if !causes[i].is_empty() {
                    CleanupDecision::Retained
                } else if roots[i].is_some() {
                    CleanupDecision::Referenced
                } else if !coverage_gaps.is_empty() {
                    CleanupDecision::Refused
                } else {
                    CleanupDecision::EligibleInDeclaredScope
                };
                let root = roots[i].map(|index| spec.resources[index].id.clone());
                let parent = parents[i].map(|index| spec.resources[index].id.clone());
                (
                    candidates.contains(resource.id.as_str()),
                    decision,
                    root,
                    parent,
                )
            })
            .collect::<Vec<_>>();
        let findings = spec
            .resources
            .into_iter()
            .zip(causes)
            .zip(decisions)
            .map(
                |((resource, causes), (requested, decision, root, retained_by))| {
                    (
                        resource.id.clone(),
                        CleanupFinding {
                            resource,
                            requested,
                            decision,
                            causes,
                            root,
                            retained_by,
                        },
                    )
                },
            )
            .collect();
        Ok(Self {
            nickel: nickel.to_vec(),
            report: CleanupReport {
                format_version: 1,
                id: spec.id,
                nickel_sha256: files::hash(nickel),
                composition_sha256: fingerprint,
                source_receipt_sha256: spec.source_receipt_sha256,
                scope: spec.scope,
                coverage: spec.coverage,
                coverage_gaps,
                findings,
                deletion_authorized: false,
            },
        })
    }
    pub fn nickel_source(&self) -> &[u8] {
        &self.nickel
    }
    pub fn report(&self) -> &CleanupReport {
        &self.report
    }
}
