use super::{
    Deprecation, PackageIdentity,
    admission::Ownership,
    contract, files, invalid,
    inventory::{Inventory, RECEIPT},
};
use crate::{
    Error,
    raw_document::{Limits, RawDocument},
    snapshot::Snapshot,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
pub(super) const RECEIPT_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PackageDeprecation {
    pub package: String,
    pub declaration: Deprecation,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt {
    pub format_version: u32,
    pub base: Snapshot,
    pub base_release: String,
    pub base_release_module: String,
    pub base_catalogue_version: String,
    pub catalogue_version: String,
    pub packages: Vec<PackageIdentity>,
    pub ownership: Ownership,
    pub deprecations: Vec<PackageDeprecation>,
    pub outputs: Inventory,
}
impl Receipt {
    fn check(&self) -> Result<(), Error> {
        if self.format_version != 1
            || !contract::sha(&self.base.sha256)
            || self.base.files.is_empty()
            || self.base.files.len() > 65_536
            || self.base.bytes > 256 * 1024 * 1024
            || self
                .base
                .files
                .iter()
                .any(|(path, digest)| !base_path(path) || !contract::sha(digest))
            || !self.base.files.contains_key("catalogue/manifest.ncl")
            || !self.base.files.contains_key(&self.base_release_module)
            || !self.base_release_module.starts_with("catalogue/")
            || self.base_release_module == "catalogue/manifest.ncl"
            || self.base_release.is_empty()
            || self.base_release.len() > 512
            || self.base_catalogue_version.len() > 128
            || self.catalogue_version.len() > 128
            || !crate::dataset::release_version(&self.base_catalogue_version)
            || !crate::dataset::release_version(&self.catalogue_version)
            || self.base_catalogue_version == self.catalogue_version
            || self.packages.is_empty()
            || self.packages.len() > 64
            || self.packages.windows(2).any(|p| p[0].id >= p[1].id)
            || self
                .packages
                .iter()
                .any(|p| !contract::package_id(&p.id) || !contract::sha(&p.manifest_sha256))
        {
            return Err(invalid("invalid composition receipt or base inventory"));
        }
        self.outputs.check()
    }
}
fn base_path(path: &str) -> bool {
    files::relative(path)
        && path.ends_with(".ncl")
        && !path.starts_with("catalogue/packages/")
        && [
            "catalogue/",
            "reference/",
            "correspondences/",
            "crates/ecspect-core/reference/",
        ]
        .iter()
        .any(|p| path.starts_with(p))
}

/// Constructed only by admission or verified reconstruction. A receipt decoded
/// from disk is not itself a Composition. Structural proof is not authorization,
/// semantic equivalence, crash durability, or an analytical publication receipt.
#[derive(Serialize)]
#[serde(transparent)]
pub struct Composition {
    pub(super) receipt: Receipt,
    #[serde(skip)]
    pub(super) source_receipt_sha256: String,
}
impl Composition {
    /// Exact verified receipt bytes, including formatting. Unlike `fingerprint`,
    /// this identity can change after canonical replay of the same composition.
    pub fn source_receipt_fingerprint(&self) -> &str {
        &self.source_receipt_sha256
    }
    pub(crate) fn owns_field(&self, path: &str) -> bool {
        self.receipt.ownership.owns_field(path)
    }
    /// The manifest ID whose release was projected to the candidate version.
    pub fn release_id(&self) -> &str {
        &self.receipt.base_release
    }
    pub fn catalogue_version(&self) -> &str {
        &self.receipt.catalogue_version
    }
    pub fn base_fingerprint(&self) -> &str {
        &self.receipt.base.sha256
    }
    pub fn packages(&self) -> &[PackageIdentity] {
        &self.receipt.packages
    }
    pub fn deprecations(&self) -> &[PackageDeprecation] {
        &self.receipt.deprecations
    }
    /// Canonical derived receipt identity, independent of acquisition paths and JSON whitespace.
    pub fn fingerprint(&self) -> Result<String, Error> {
        Ok(files::hash(&self.bytes()?))
    }
    pub(super) fn bytes(&self) -> Result<Vec<u8>, Error> {
        self.receipt.check()?;
        let bytes = serde_json::to_vec(&self.receipt)?;
        if bytes.len() > RECEIPT_BYTES {
            return Err(invalid("composition receipt byte budget exceeded"));
        }
        Ok(bytes)
    }
    pub(crate) fn check_sources(&self, root: &Path) -> Result<(), Error> {
        if files::hash(&files::read(&root.join(RECEIPT), RECEIPT_BYTES)?)
            != self.source_receipt_sha256
            || Inventory::capture(root)? != self.receipt.outputs
        {
            return Err(invalid("verified composition sources changed"));
        }
        Ok(())
    }
}

pub(super) struct Input {
    pub root: PathBuf,
    pub receipt: Receipt,
    raw: Vec<u8>,
}
impl Input {
    pub fn open(root: &Path) -> Result<Option<Self>, Error> {
        files::no_links(root)?;
        let root = root.canonicalize()?;
        files::no_links(&root.join("catalogue"))?;
        let composition = std::fs::symlink_metadata(root.join("composition"));
        match composition {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                match std::fs::symlink_metadata(root.join("catalogue/packages")) {
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                    Err(e) => return Err(e.into()),
                    Ok(_) => {
                        return Err(invalid(
                            "package sources present without a composition receipt",
                        ));
                    }
                }
            }
            Err(e) => return Err(e.into()),
            Ok(m) if !m.is_dir() || m.file_type().is_symlink() => {
                return Err(invalid("regular composition directory required"));
            }
            Ok(_) => {}
        }
        let raw = files::read(&root.join(RECEIPT), RECEIPT_BYTES)?;
        let value = RawDocument::parse_with_limits(
            &raw,
            Limits {
                max_bytes: RECEIPT_BYTES,
                max_nodes: 1_000_000,
                max_depth: 64,
            },
        )?
        .to_value_exact()?;
        let receipt: Receipt = serde_json::from_value(value)?;
        receipt.check()?;
        let input = Self { root, receipt, raw };
        input.unchanged()?;
        Ok(Some(input))
    }
    pub fn read(&self, name: &str, limit: usize) -> Result<Vec<u8>, Error> {
        if !files::relative(name) {
            return Err(invalid("invalid retained input path"));
        }
        let digest = self
            .receipt
            .outputs
            .files
            .get(name)
            .ok_or_else(|| invalid("retained input absent from output inventory"))?;
        let bytes = files::read(&self.root.join(name), limit)?;
        if files::hash(&bytes) != *digest {
            return Err(invalid("retained input changed during reconstruction"));
        }
        Ok(bytes)
    }
    pub fn unchanged(&self) -> Result<(), Error> {
        if files::read(&self.root.join(RECEIPT), RECEIPT_BYTES)? != self.raw
            || Inventory::capture(&self.root)? != self.receipt.outputs
        {
            return Err(invalid("composition source inventory or receipt differs"));
        }
        Ok(())
    }
    pub fn raw_hash(&self) -> String {
        files::hash(&self.raw)
    }
}
