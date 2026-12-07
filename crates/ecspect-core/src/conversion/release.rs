//! Published OCSF sources supported by the conversion compiler.
use super::{evaluate_verified, invalid};
use crate::{
    Error,
    packages::{ObservationState, files, retirement::observe},
    raw_document::{Kind, RawNode},
};
use serde_json::Value;
use std::path::Path;

/// An independently pinned published OCSF source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OcsfRelease {
    V1_9_0,
    V1_10_0,
}

impl OcsfRelease {
    /// Resolve an exact published version.
    ///
    /// # Errors
    /// Refuses unknown versions and aliases.
    pub fn parse(version: &str) -> Result<Self, Error> {
        match version {
            "1.9.0" => Ok(Self::V1_9_0),
            "1.10.0" => Ok(Self::V1_10_0),
            _ => Err(invalid("unsupported OCSF release")),
        }
    }

    pub const fn version(self) -> &'static str {
        match self {
            Self::V1_9_0 => "1.9.0",
            Self::V1_10_0 => "1.10.0",
        }
    }

    pub const fn nickel_sha256(self) -> &'static str {
        match self {
            Self::V1_9_0 => "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee",
            Self::V1_10_0 => "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697",
        }
    }

    pub const fn reference_path(self) -> &'static str {
        match self {
            Self::V1_9_0 => "reference/ocsf/1.9.0.ncl",
            Self::V1_10_0 => "reference/ocsf/1.10.0.ncl",
        }
    }

    pub const fn registry_directory(self) -> &'static str {
        match self {
            Self::V1_9_0 => "correspondences/native",
            Self::V1_10_0 => "correspondences/native/1.10.0",
        }
    }

    /// Upstream requirement for OS version, service-pack name and service-pack version.
    pub(super) const fn os_version_requirement(self) -> &'static str {
        match self {
            Self::V1_9_0 => "optional",
            Self::V1_10_0 => "recommended",
        }
    }

    /// Caller-supplied reference fragments from the original projection helpers
    /// may omit a version. Their historical vocabulary is OCSF 1.9.0.
    pub(crate) fn from_reference(reference: &Value) -> Result<Self, Error> {
        match reference.get("version") {
            None => Ok(Self::V1_9_0),
            Some(Value::String(version)) => Self::parse(version),
            Some(_) => Err(invalid("invalid OCSF reference version")),
        }
    }

    pub(crate) fn load(self, root: &Path) -> Result<Value, Error> {
        let bytes = files::read(&root.join(self.reference_path()), 8 * 1024 * 1024)?;
        let reference = evaluate_verified(&bytes, self.nickel_sha256())?;
        if reference["version"].as_str() != Some(self.version()) {
            return Err(invalid(
                "OCSF reference version differs from selected release",
            ));
        }
        Ok(reference)
    }
}

/// Events may omit the metadata version. Every reported version must match exactly.
pub(super) fn accepts_metadata(root: RawNode<'_>, expected: &str) -> bool {
    let version = observe(root, &["metadata", "version"]);
    root.get("metadata")
        .is_none_or(|m| m.kind() == Kind::Object)
        && matches!(
            version.observation.state,
            ObservationState::Present | ObservationState::Absent
        )
        && version.node.is_none_or(|v| v.string() == Some(expected))
}
