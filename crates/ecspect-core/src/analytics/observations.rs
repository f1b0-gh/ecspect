//! Native, per-occurrence storage preparation. No transport or publication claim.
//!
//! Adapted from the historical observable store's source identity and occurrence
//! boundary. Native plans replace its Value/f64 bridge. Encoded limits are not
//! an aggregate RSS bound; source documents and compiled plans remain caller-owned.
pub mod query;
pub mod typed;
pub mod values;
use crate::{
    analytics::DatasetDescriptor,
    dataset::DatasetPlan,
    observables::{
        Registry,
        extract::{
            ExtractedValue, ExtractionDiagnostic, ExtractionError, ExtractionLimits,
            ObservableOccurrence,
        },
    },
    raw_document::RawDocument,
    validation::{Diagnostic, SemanticStatus},
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fmt,
    io::{self, Write},
};

const MAX_RECORDS: usize = 10_000;
const MAX_RECORD_BYTES: usize = 512 * 1024;
const MAX_TOTAL_BYTES: usize = 8 * 1024 * 1024;
const FORMAT: &str = "ecspect-native-observation-v2";

/// Producer-owned identity. The producer must preserve it across retries and
/// distinguish separate source occurrences even when their log contents match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ObservationSource {
    tenant: String,
    producer: String,
    occurrence_id: String,
}
impl ObservationSource {
    /// # Errors
    /// Each token must be nonempty, at most 256 UTF-8 bytes and contain no controls.
    pub fn new(
        tenant: &str,
        producer: &str,
        occurrence_id: &str,
    ) -> Result<Self, PreparationError> {
        for token in [tenant, producer, occurrence_id] {
            if token.is_empty() || token.len() > 256 || token.chars().any(char::is_control) {
                return Err(PreparationError::Invalid("source identity token"));
            }
        }
        Ok(Self {
            tenant: tenant.into(),
            producer: producer.into(),
            occurrence_id: occurrence_id.into(),
        })
    }
}

/// Separate encoded-byte/entry limits. Diagnostics retain the extractor's own
/// output budget, independent of the stored record byte total.
#[derive(Debug, Clone, Copy)]
pub struct StorageLimits {
    pub records: usize,
    pub record_bytes: usize,
    pub total_bytes: usize,
    pub extraction: ExtractionLimits,
}
impl Default for StorageLimits {
    fn default() -> Self {
        Self {
            records: MAX_RECORDS,
            record_bytes: MAX_RECORD_BYTES,
            total_bytes: MAX_TOTAL_BYTES,
            extraction: ExtractionLimits::default(),
        }
    }
}
impl StorageLimits {
    fn check(self) -> Result<(), PreparationError> {
        let maximum = Self::default();
        let bounds = [
            (self.records, maximum.records),
            (self.record_bytes, maximum.record_bytes),
            (self.total_bytes, maximum.total_bytes),
            (self.extraction.visits, maximum.extraction.visits),
            (
                self.extraction.working_bytes,
                maximum.extraction.working_bytes,
            ),
            (
                self.extraction.output_bytes,
                maximum.extraction.output_bytes,
            ),
            (self.extraction.results, maximum.extraction.results),
            (self.extraction.diagnostics, maximum.extraction.diagnostics),
        ];
        if bounds.iter().any(|(value, cap)| value > cap) {
            return Err(PreparationError::Invalid("storage budget exceeds hard cap"));
        }
        Ok(())
    }
}

/// Owned diagnostic retains the native field error and defining source ID.
#[derive(Debug, Serialize)]
pub struct AdmissionDiagnostic {
    pub source: String,
    pub diagnostic: Diagnostic,
}

#[derive(Debug)]
#[non_exhaustive]
pub enum PreparationError {
    Invalid(&'static str),
    EventRefused(Vec<AdmissionDiagnostic>),
    Limit(&'static str),
    Native(crate::Error),
    Extraction(ExtractionError),
    Encoding(serde_json::Error),
    ReadbackMismatch,
    TypedValue {
        observable: String,
        member: String,
        path: String,
        cause: Box<values::ValueError>,
    },
}
impl fmt::Display for PreparationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(detail) => write!(f, "invalid observation preparation: {detail}"),
            Self::EventRefused(_) => f.write_str("event refused by native dataset admission"),
            Self::Limit(kind) => write!(f, "observation preparation exceeds {kind}"),
            Self::Native(error) => write!(f, "native observation preparation: {error}"),
            Self::Extraction(error) => write!(f, "observation extraction: {error}"),
            Self::Encoding(error) => write!(f, "observation encoding: {error}"),
            Self::TypedValue {
                observable,
                member,
                path,
                cause,
            } => write!(
                f,
                "typed observation {observable}/{member} at {path}: {cause}"
            ),
            Self::ReadbackMismatch => {
                f.write_str("observation readback differs from prepared record")
            }
        }
    }
}
impl Error for PreparationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Native(e) => Some(e),
            Self::Extraction(e) => Some(e),
            Self::Encoding(e) => Some(e),
            Self::TypedValue { cause, .. } => Some(cause.as_ref()),
            _ => None,
        }
    }
}

/// Reusable borrowing plan; descriptors are produced once, not once per record.
pub struct PreparationPlan<'p> {
    dataset: &'p DatasetPlan,
    registry: &'p Registry,
    selection: &'p str,
    names: Vec<&'p str>,
    value_plans: typed::ValuePlans,
    descriptor: DatasetDescriptor,
    fingerprint: String,
}
impl<'p> PreparationPlan<'p> {
    /// Empty names selects all admitted recipes. Explicit names are canonicalized.
    /// This admits source contracts; event semantics remain unevaluated.
    ///
    /// # Errors
    /// Refuses foreign snapshots/compositions, unknown selections/names, repeated
    /// names, oversized selections and invalid native analytical metadata.
    pub fn new(
        dataset: &'p DatasetPlan,
        registry: &'p Registry,
        selection: &'p str,
        names: &[&'p str],
    ) -> Result<Self, PreparationError> {
        if dataset.catalogue_fingerprint() != registry.catalogue_fingerprint() {
            return Err(PreparationError::Invalid(
                "dataset and registry snapshots differ",
            ));
        }
        let dataset_composition = dataset
            .composition()
            .map(|c| c.fingerprint())
            .transpose()
            .map_err(PreparationError::Native)?;
        let registry_composition = registry
            .composition()
            .map(|c| c.fingerprint())
            .transpose()
            .map_err(PreparationError::Native)?;
        if dataset_composition != registry_composition {
            return Err(PreparationError::Invalid(
                "dataset and registry compositions differ",
            ));
        }
        if dataset.base_plan(selection).is_none() {
            return Err(PreparationError::Invalid("unknown dataset selection"));
        }
        if names.len() > 4096 || names.iter().any(|n| n.len() > 128) {
            return Err(PreparationError::Invalid("observable selection bound"));
        }
        let mut names: Vec<_> = if names.is_empty() {
            registry
                .plan()
                .definitions()
                .keys()
                .map(String::as_str)
                .collect()
        } else {
            names.to_vec()
        };
        if names.len() > 4096 {
            return Err(PreparationError::Invalid("observable selection bound"));
        }
        names.sort_unstable();
        if names.windows(2).any(|pair| pair[0] == pair[1])
            || names.iter().any(|name| registry.plan().get(name).is_none())
        {
            return Err(PreparationError::Invalid("unknown or repeated observable"));
        }
        let value_plans = typed::compile(registry.plan(), &names)?;
        let descriptor =
            DatasetDescriptor::from_dataset(dataset).map_err(PreparationError::Native)?;
        let identity = (
            "ecspect-native-observation-plan-v2",
            descriptor.fingerprint(),
            registry.fingerprint(),
            selection,
            &names,
        );
        let fingerprint = hash(&encode(&identity, MAX_TOTAL_BYTES, "plan bytes")?);
        Ok(Self {
            dataset,
            registry,
            selection,
            names,
            value_plans,
            descriptor,
            fingerprint,
        })
    }
    pub fn descriptor(&self) -> &DatasetDescriptor {
        &self.descriptor
    }
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    /// Validate before extraction, then encode all occurrences atomically in memory.
    /// A successful result proves declared structural admission only. It neither
    /// publishes records nor proves producer semantics or extraction completeness.
    ///
    /// # Errors
    /// Refuses invalid budgets, native admission errors, extraction failures or any
    /// output exceeding a cap. No partial batch is returned on error.
    pub fn prepare(
        &self,
        source: &ObservationSource,
        event: &RawDocument<'_>,
        limits: StorageLimits,
    ) -> Result<PreparedObservations, PreparationError> {
        limits.check()?;
        let validation = self
            .dataset
            .validate(self.selection, event)
            .map_err(PreparationError::Native)?;
        if !validation.structure_valid() {
            return Err(PreparationError::EventRefused(
                validation
                    .diagnostics
                    .into_iter()
                    .map(|d| AdmissionDiagnostic {
                        source: d.source.id.clone(),
                        diagnostic: d.diagnostic,
                    })
                    .collect(),
            ));
        }
        let report = self
            .registry
            .extract(event, &self.names, limits.extraction)
            .map_err(PreparationError::Extraction)?
            .extraction;
        if report.occurrences.len() > limits.records {
            return Err(PreparationError::Limit("record count"));
        }
        let mut records = Vec::new();
        let mut total = 0usize;
        for occurrence in &report.occurrences {
            let remaining = limits
                .total_bytes
                .checked_sub(total)
                .ok_or(PreparationError::Limit("total bytes"))?;
            let (cap, kind) = if remaining < limits.record_bytes {
                (remaining, "total bytes")
            } else {
                (limits.record_bytes, "record bytes")
            };
            let members = typed::bind(
                self.registry.plan(),
                &self.value_plans,
                occurrence,
                cap,
                kind,
            )?;
            let body = Body {
                format: FORMAT,
                source,
                preparation_sha256: &self.fingerprint,
                registry_sha256: self.registry.fingerprint(),
                descriptor_sha256: self.descriptor.fingerprint(),
                selection: self.selection,
                semantics: &validation.semantics,
                event_ids: &report.event_ids,
                occurrence,
                members: &members,
            };
            let bytes = encode(&body, cap, kind)?;
            total = total
                .checked_add(bytes.len())
                .ok_or(PreparationError::Limit("total bytes"))?;
            records.push(PreparedObservation {
                id: hash(&bytes),
                bytes: bytes.into_boxed_slice(),
                definition: occurrence.name.clone(),
                alternative: occurrence.alternative,
                owner: occurrence.owner.clone(),
                members: members.into_boxed_slice(),
            });
        }
        Ok(PreparedObservations {
            source: source.clone(),
            plan_fingerprint: self.fingerprint.clone(),
            records,
            diagnostics: report.diagnostics,
            encoded_bytes: total,
            limits,
        })
    }
}

#[derive(Serialize)]
struct Body<'a, 'd> {
    format: &'static str,
    source: &'a ObservationSource,
    preparation_sha256: &'a str,
    registry_sha256: &'a str,
    descriptor_sha256: &'a str,
    selection: &'a str,
    semantics: &'a SemanticStatus,
    event_ids: &'a [ExtractedValue<'d>],
    occurrence: &'a ObservableOccurrence<'d>,
    members: &'a [typed::StoredMember],
}

/// Private construction prevents unvalidated external reports becoming records.
#[derive(Debug)]
pub struct PreparedObservation {
    id: String,
    bytes: Box<[u8]>,
    definition: String,
    alternative: usize,
    owner: String,
    members: Box<[typed::StoredMember]>,
}
impl PreparedObservation {
    pub fn definition(&self) -> &str {
        &self.definition
    }
    pub fn alternative(&self) -> usize {
        self.alternative
    }
    pub fn owner(&self) -> &str {
        &self.owner
    }
    pub fn members(&self) -> &[typed::StoredMember] {
        &self.members
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    /// Exact confirmation against trusted prepared bytes, not a self-claimed hash.
    /// Does not prove absence of duplicate physical rows or terminal command success.
    ///
    /// # Errors
    /// Refuses a different identifier or any different bytes, including whitespace.
    pub fn verify_readback(&self, id: &str, bytes: &[u8]) -> Result<(), PreparationError> {
        if id != self.id || bytes != self.bytes.as_ref() {
            return Err(PreparationError::ReadbackMismatch);
        }
        Ok(())
    }
}
#[derive(Debug)]
pub struct PreparedObservations {
    source: ObservationSource,
    plan_fingerprint: String,
    records: Vec<PreparedObservation>,
    diagnostics: Vec<ExtractionDiagnostic>,
    encoded_bytes: usize,
    limits: StorageLimits,
}
impl PreparedObservations {
    pub fn source(&self) -> &ObservationSource {
        &self.source
    }
    pub fn plan_fingerprint(&self) -> &str {
        &self.plan_fingerprint
    }
    pub fn records(&self) -> &[PreparedObservation] {
        &self.records
    }
    pub fn diagnostics(&self) -> &[ExtractionDiagnostic] {
        &self.diagnostics
    }
    pub fn encoded_bytes(&self) -> usize {
        self.encoded_bytes
    }
    pub fn limits(&self) -> StorageLimits {
        self.limits
    }
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
struct BoundedBytes {
    bytes: Vec<u8>,
    limit: usize,
    exceeded: bool,
}
impl Write for BoundedBytes {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self
            .bytes
            .len()
            .checked_add(bytes.len())
            .is_none_or(|size| size > self.limit)
        {
            self.exceeded = true;
            return Err(io::Error::other("observation byte cap"));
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
fn encode(
    value: &impl Serialize,
    limit: usize,
    kind: &'static str,
) -> Result<Vec<u8>, PreparationError> {
    let mut out = BoundedBytes {
        bytes: Vec::new(),
        limit,
        exceeded: false,
    };
    if let Err(error) = serde_json::to_writer(&mut out, value) {
        return Err(if out.exceeded {
            PreparationError::Limit(kind)
        } else {
            PreparationError::Encoding(error)
        });
    }
    Ok(out.bytes)
}
