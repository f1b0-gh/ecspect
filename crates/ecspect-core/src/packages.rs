//! Captured local package inputs. Capture does not admit custom definitions,
//! qualify replacement semantics, or publish a composed catalogue.
mod admission;
pub(crate) mod capture;
mod cleanup;
mod compose;
mod contract;
pub(crate) mod files;
mod imports;
mod inventory;
mod projection;
mod receipt;
pub(crate) mod registry_sources;
mod replay;
pub(crate) mod retirement;
mod staging;
pub(crate) mod transition;

pub use cleanup::{
    CleanupArtifact, CleanupCoverage, CleanupDecision, CleanupFinding, CleanupKind, CleanupPlan,
    CleanupReference, CleanupReport, CleanupResource, CleanupRetention, CleanupScope, CoverageGap,
    CoverageState, RetentionCause,
};
pub use compose::prepare;
pub use receipt::{Composition, PackageDeprecation};
pub use replay::{replay, verify};
pub use retirement::{
    AuditMode, DeprecationAudit, DeprecationFinding, DeprecationReport, FieldObservation,
    ObservationState, RetirementStatus,
};
pub use transition::{
    Conversion, ConversionOutcome, ConversionReport, ExampleReceipt, Operation, Refusal,
    RuleEffect, RuleResult, SemanticDecision, TransitionIdentity, TransitionPlan,
    ValuePreservation,
};

use crate::{Error, catalogue::Catalogue, snapshot::Snapshot};
pub use contract::{Deprecation, Migration, MigrationKind};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

/// Recheck retained inputs without evaluating Nickel. Plain roots must remain plain.
pub(crate) fn check_sources(root: &Path, composition: Option<&Composition>) -> Result<(), Error> {
    if let Some(composition) = composition {
        return composition.check_sources(root);
    }
    for marker in ["composition", "catalogue/packages"] {
        match std::fs::symlink_metadata(root.join(marker)) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
            Ok(_) => return Err(invalid("composition appeared during source preparation")),
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackageIdentity {
    pub id: String,
    pub version: String,
    pub maintainer: String,
    pub manifest_sha256: String,
}

/// Immutable captured input bytes and strictly decoded declarations.
pub struct CapturedPackage {
    identity: PackageIdentity,
    manifest: contract::Manifest,
    manifest_source: Vec<u8>,
    files: BTreeMap<String, Vec<u8>>,
}
impl CapturedPackage {
    pub fn identity(&self) -> &PackageIdentity {
        &self.identity
    }
    pub fn manifest_source(&self) -> &[u8] {
        &self.manifest_source
    }
    pub fn source(&self, path: &str) -> Option<&[u8]> {
        self.files.get(path).map(Vec::as_slice)
    }
    pub fn files(&self) -> impl ExactSizeIterator<Item = (&str, &[u8])> {
        self.files
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
    }
    /// Declared migration intent; target admission and semantic proof are separate.
    pub fn deprecations(&self) -> &[Deprecation] {
        &self.manifest.deprecations
    }
}

pub struct PackageSet {
    base: Snapshot,
    plan: contract::Plan,
    packages: Vec<CapturedPackage>,
}
impl PackageSet {
    /// Capture 1..64 pinned packages against one unchanged local base snapshot.
    /// Inputs are trusted Nickel, not sandboxed programs. Metadata cannot import.
    /// Every retained `.ncl` payload must parse and import only retained Nickel
    /// helpers in the same package, without cycles, even in unevaluated terms.
    pub fn capture(base: &Catalogue, plan: &Path) -> Result<Self, Error> {
        capture::capture(base, plan)
    }
    pub fn packages(&self) -> &[CapturedPackage] {
        &self.packages
    }
    pub fn base_fingerprint(&self) -> &str {
        &self.base.sha256
    }
    pub fn candidate_version(&self) -> &str {
        &self.plan.catalogue_version
    }
    /// Declared dependency reachability, not proof of ownership or compatibility
    /// of the fields referenced by a definition. Unknown owners never qualify.
    pub fn allows_dependency(&self, owner: &str, dependency: &str) -> bool {
        let by_id: BTreeMap<_, _> = self
            .packages
            .iter()
            .map(|p| (p.identity.id.as_str(), p))
            .collect();
        if !by_id.contains_key(owner) || !by_id.contains_key(dependency) {
            return false;
        }
        let mut pending = vec![owner];
        let mut seen = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if id == dependency {
                return true;
            }
            if seen.insert(id)
                && let Some(package) = by_id.get(id)
            {
                pending.extend(package.manifest.dependencies.iter().map(|d| d.id.as_str()));
            }
        }
        false
    }
}
