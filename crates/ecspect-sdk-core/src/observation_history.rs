//! Host-owned local structural-admission receipts, independent of analytical rows.
//! The host protects this directory and its ancestors from outside replacement.
//! Receipt existence is not service publication confirmation or ingestion coverage.
use crate::descriptor_store::DescriptorRegistry;
use ecspect_core::analytics::observations::{
    PreparationPlan, PreparedObservations,
    query::{Lookup, QueryError},
};
use std::{
    error::Error,
    fmt,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

const FORMAT: &str = "ecspect-observation-admission-v1";
const TEMP_ATTEMPTS: usize = 64;
static NEXT: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
#[non_exhaustive]
pub enum HistoryError {
    Invalid(&'static str),
    Ambiguous,
    ReceiptConflict,
    CandidateMismatch,
    Io(io::Error),
    Native(ecspect_core::Error),
    Query(QueryError),
}
impl fmt::Display for HistoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(reason) => write!(f, "invalid historical observation: {reason}"),
            Self::Ambiguous => {
                f.write_str("historical candidate needs positive copies and one record variant")
            }
            Self::ReceiptConflict => f.write_str(
                "historical admission receipt conflicts with the expected identity/plan",
            ),
            Self::CandidateMismatch => {
                f.write_str("historical candidate does not satisfy the admitted query")
            }
            Self::Io(e) => write!(f, "historical admission I/O: {e}"),
            Self::Native(e) => write!(f, "historical admission descriptor: {e}"),
            Self::Query(e) => write!(f, "historical candidate verification: {e}"),
        }
    }
}
impl Error for HistoryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Native(e) => Some(e),
            Self::Query(e) => Some(e),
            _ => None,
        }
    }
}
impl From<io::Error> for HistoryError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Untrusted backend input; counts describe matching rows, not global copies.
#[derive(Clone, Copy)]
pub struct Candidate<'a> {
    pub id: &'a str,
    pub record: &'a [u8],
    pub matched_copies: u64,
    pub matched_variants: u64,
}
/// Privately constructed only after local authority and original-value checks.
pub struct HistoricalHit<'a> {
    candidate: Candidate<'a>,
}
impl<'a> HistoricalHit<'a> {
    pub fn id(&self) -> &'a str {
        self.candidate.id
    }
    pub fn bytes(&self) -> &'a [u8] {
        self.candidate.record
    }
    pub fn matched_copies(&self) -> u64 {
        self.candidate.matched_copies
    }
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ReceiptPublication {
    pub created: usize,
    pub already_present: usize,
}

pub struct AdmissionRegistry {
    root: PathBuf,
    directory: File,
    descriptors: DescriptorRegistry,
}
struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
fn digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn receipt(plan: &str, id: &str) -> Result<Vec<u8>, HistoryError> {
    if !digest(plan) || !digest(id) {
        return Err(HistoryError::Invalid("lowercase SHA-256 identity required"));
    }
    Ok(format!("{FORMAT}\n{plan}\n{id}\n").into_bytes())
}
impl AdmissionRegistry {
    /// The caller chooses an existing protected directory; never use a path
    /// supplied by an untrusted row. Filesystem hard links and syncing are required.
    pub fn open(root: &Path) -> Result<Self, HistoryError> {
        let descriptors = DescriptorRegistry::open(root).map_err(HistoryError::Native)?;
        let root = root.canonicalize()?;
        let directory = File::open(&root)?;
        Ok(Self {
            root,
            directory,
            descriptors,
        })
    }
    fn read(&self, id: &str, expected: &[u8]) -> Result<File, HistoryError> {
        let path = self.root.join(format!("{id}.admission"));
        if !fs::symlink_metadata(&path)?.file_type().is_file() {
            return Err(HistoryError::Invalid(
                "admission receipt must be a regular file, not a link",
            ));
        }
        let mut file = File::open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.len() != expected.len() as u64 {
            return Err(HistoryError::ReceiptConflict);
        }
        let mut bytes = Vec::with_capacity(expected.len() + 1);
        (&mut file)
            .take(expected.len() as u64 + 1)
            .read_to_end(&mut bytes)?;
        if bytes != expected {
            return Err(HistoryError::ReceiptConflict);
        }
        Ok(file)
    }
    fn existing(&self, id: &str, expected: &[u8]) -> Result<(), HistoryError> {
        self.read(id, expected)?.sync_all()?;
        self.directory.sync_all()?;
        Ok(())
    }
    fn temporary(&self) -> Result<(Temporary, File), HistoryError> {
        for _ in 0..TEMP_ATTEMPTS {
            let path = self.root.join(format!(
                ".ecspect-admission-{}-{}.tmp",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match File::options().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok((Temporary(path), file)),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e.into()),
            }
        }
        Err(HistoryError::Invalid(
            "admission temporary-name collision budget exceeded",
        ))
    }
    /// Preserve admission evidence before dispatch. This never dispatches a command.
    /// A failure may leave earlier valid receipts. Retry the same batch to reconcile;
    /// existing conflicting entries are never overwritten or silently replaced.
    pub fn publish(
        &self,
        plan: &PreparationPlan<'_>,
        batch: &PreparedObservations,
    ) -> Result<ReceiptPublication, HistoryError> {
        if batch.plan_fingerprint() != plan.fingerprint() {
            return Err(HistoryError::Invalid("batch and plan differ"));
        }
        self.descriptors
            .publish(plan.descriptor())
            .map_err(HistoryError::Native)?;
        let mut report = ReceiptPublication::default();
        for record in batch.records() {
            let expected = receipt(plan.fingerprint(), record.id())?;
            let destination = self.root.join(format!("{}.admission", record.id()));
            match fs::symlink_metadata(&destination) {
                Ok(_) => {
                    self.existing(record.id(), &expected)?;
                    report.already_present += 1;
                    continue;
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
            let (temporary, mut file) = self.temporary()?;
            file.write_all(&expected)?;
            file.sync_all()?;
            let created = match fs::hard_link(&temporary.0, &destination) {
                Ok(()) => true,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => false,
                Err(e) => return Err(e.into()),
            };
            fs::remove_file(&temporary.0)?;
            if created {
                self.directory.sync_all()?;
                report.created += 1;
            } else {
                self.existing(record.id(), &expected)?;
                report.already_present += 1;
            }
        }
        Ok(report)
    }
    /// Resolve authority outside the analytical row, then recompute its predicates.
    /// Positive backend counts do not prove a complete page or terminal publication.
    pub fn verify<'a>(
        &self,
        plan: &PreparationPlan<'_>,
        lookup: &Lookup<'_, '_>,
        candidate: Candidate<'a>,
    ) -> Result<HistoricalHit<'a>, HistoryError> {
        if candidate.matched_copies == 0 || candidate.matched_variants != 1 {
            return Err(HistoryError::Ambiguous);
        }
        let expected = receipt(plan.fingerprint(), candidate.id)?;
        self.read(candidate.id, &expected)?;
        self.descriptors
            .read(plan.descriptor().fingerprint(), plan.descriptor())
            .map_err(HistoryError::Native)?;
        if !lookup
            .check_candidate(plan, candidate.id, candidate.record)
            .map_err(HistoryError::Query)?
        {
            return Err(HistoryError::CandidateMismatch);
        }
        Ok(HistoricalHit { candidate })
    }
}
