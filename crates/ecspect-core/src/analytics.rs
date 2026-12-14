//! Shared native analytical metadata, independent of physical storage adapters.
//!
//! A descriptor identifies the admitted native contract, not a physical Parquet
//! schema, an executable validator, or a publication receipt. Readers still need
//! the trusted Nickel sources and native plan. Store this immutable artifact once
//! and reference it by fingerprint instead of copying it into every event/footer.
pub mod observations;
pub mod selection;

use crate::{
    Error,
    dataset::DatasetPlan,
    packages::{PackageDeprecation, PackageIdentity},
    raw_document::KeyBoundary,
    validation::{MappingCardinality, MappingRepresentation, MappingShape},
};
use serde::{Serialize, Serializer, ser::SerializeMap};
use sha2::{Digest, Sha256};
use std::io::{self, Write};

const MAX_DESCRIPTOR_BYTES: usize = 8 * 1024 * 1024;

/// One immutable byte buffer shared by a dataset's analytical files.
/// There is intentionally no constructor accepting an arbitrary external hash.
pub struct DatasetDescriptor {
    bytes: Vec<u8>,
    fingerprint: String,
}
impl DatasetDescriptor {
    /// Compile all admitted selections, including package advisories.
    /// No source is reloaded and no event is accepted by creating this descriptor.
    ///
    /// # Errors
    /// Refuses incompatible field shapes or an encoded descriptor exceeding 8 MiB.
    pub fn from_dataset(plan: &DatasetPlan) -> Result<Self, Error> {
        let shape = plan.mapping_shape()?;
        let composition_sha256 = plan.composition().map(|c| c.fingerprint()).transpose()?;
        let body = Body {
            format: "ecspect-native-dataset-descriptor-v1",
            dataset: &plan.config().dataset,
            catalogue_version: &plan.config().catalogue_version,
            ecs_version: &plan.config().ecs_version,
            catalogue_sha256: plan.catalogue_fingerprint(),
            dataset_source_sha256: plan.source_fingerprint(),
            selection_ids: plan.selection_ids().collect(),
            composition_sha256,
            packages: plan.composition().map_or(&[], |c| c.packages()),
            catalogue_advisories: plan.catalogue_advisories(),
            fields: Fields(&shape),
        };
        let mut encoded = BoundedBytes {
            bytes: Vec::new(),
            limit: MAX_DESCRIPTOR_BYTES,
        };
        serde_json::to_writer(&mut encoded, &body)?;
        let bytes = encoded.bytes;
        Ok(Self {
            fingerprint: hash(&bytes),
            bytes,
        })
    }
    /// Stable UTF-8 JSON wire bytes. Nickel and the compiled plan remain authoritative.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }
    /// Verify resolved bytes against this trusted plan, not against their own claim.
    /// The caller supplies bounded transport/decompression and immutable storage.
    /// This method performs no I/O, reconstruction or publication confirmation.
    pub fn verify_blob(&self, reference: &str, bytes: &[u8]) -> Result<(), Error> {
        if reference != self.fingerprint {
            return Err(Error::Invalid(
                "analytical descriptor reference differs from trusted dataset".into(),
            ));
        }
        if bytes.len() > MAX_DESCRIPTOR_BYTES {
            return Err(Error::Invalid(
                "analytical descriptor byte budget exceeded".into(),
            ));
        }
        if hash(bytes) != self.fingerprint {
            return Err(Error::Invalid(
                "analytical descriptor content fingerprint mismatch".into(),
            ));
        }
        Ok(())
    }
}
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
#[derive(Serialize)]
struct Body<'a> {
    format: &'static str,
    dataset: &'a str,
    catalogue_version: &'a str,
    ecs_version: &'a str,
    catalogue_sha256: &'a str,
    dataset_source_sha256: &'a str,
    selection_ids: Vec<&'a str>,
    composition_sha256: Option<String>,
    packages: &'a [PackageIdentity],
    catalogue_advisories: &'a [PackageDeprecation],
    fields: Fields<'a>,
}
struct Fields<'a>(&'a MappingShape);
impl Serialize for Fields<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.fields().len()))?;
        for (path, field) in self.0.fields() {
            let value = Field {
                native_type: field.kind(),
                cardinality: match field.cardinality() {
                    MappingCardinality::Scalar => "scalar",
                    MappingCardinality::Array => "array",
                    MappingCardinality::ScalarOrArray => "scalar_or_array",
                },
                boundary: match field.boundary() {
                    KeyBoundary::Structural => "structural",
                    KeyBoundary::Dictionary => "dictionary",
                    KeyBoundary::Opaque => "opaque",
                    KeyBoundary::Leaf => "leaf",
                },
                literal_parent: field.has_literal_parent(),
                representations: field
                    .representations()
                    .iter()
                    .map(|value| match value {
                        MappingRepresentation::Native => "native",
                        MappingRepresentation::Dictionary => "dictionary",
                        MappingRepresentation::EpochMillis => "epoch_millis",
                        MappingRepresentation::DatePair => "date_pair",
                        MappingRepresentation::KeywordTuple => "keyword_tuple",
                    })
                    .collect(),
            };
            map.serialize_entry(path, &value)?;
        }
        map.end()
    }
}
#[derive(Serialize)]
struct Field {
    native_type: &'static str,
    cardinality: &'static str,
    boundary: &'static str,
    literal_parent: bool,
    representations: Vec<&'static str>,
}
struct BoundedBytes {
    bytes: Vec<u8>,
    limit: usize,
}
impl Write for BoundedBytes {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.limit.saturating_sub(self.bytes.len()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "analytical descriptor byte budget exceeded",
            ));
        }
        self.bytes
            .try_reserve(bytes.len())
            .map_err(io::Error::other)?;
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor_writer_accepts_the_bound_and_refuses_before_partial_extension() -> io::Result<()>
    {
        let mut out = BoundedBytes {
            bytes: Vec::new(),
            limit: 8,
        };
        out.write_all(b"123")?;
        out.write_all(b"45678")?;
        out.write_all(b"")?;
        let refusal = out
            .write_all(b"9")
            .err()
            .ok_or_else(|| io::Error::other("oversized write accepted"))?;
        assert_eq!(refusal.kind(), io::ErrorKind::InvalidData);
        assert_eq!(out.bytes, b"12345678");
        Ok(())
    }
}
