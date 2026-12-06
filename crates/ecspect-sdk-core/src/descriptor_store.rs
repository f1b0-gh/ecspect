//! Shared immutable descriptors in an explicitly configured local registry.
//!
//! The host owns this directory and prevents outside modification or replacement.
//! Hard links and directory syncing must be supported. This stores descriptors,
//! not events, snapshots, publication receipts, or garbage-collection references.
use ecspect_core::{Error, analytics::DatasetDescriptor};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);
// Bound retries when old process IDs or deliberately reserved names collide.
const TEMP_ATTEMPTS: usize = 64;

#[derive(Debug, PartialEq, Eq)]
pub enum Publication {
    Created,
    AlreadyPresent,
}

pub struct DescriptorRegistry {
    root: PathBuf,
    directory: File,
}
struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        // Only our exclusively created temporary entry is eligible for cleanup.
        // Explicit successful publication performs and checks this unlink first.
        let _ = fs::remove_file(&self.0);
    }
}
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
impl DescriptorRegistry {
    /// Open an existing host-owned directory. No registry is inferred from a file.
    pub fn open(root: &Path) -> Result<Self, Error> {
        if !fs::symlink_metadata(root)?.file_type().is_dir() {
            return Err(invalid(format!(
                "{}: descriptor registry must be a directory, not a link",
                root.display()
            )));
        }
        let root = root.canonicalize()?;
        let directory = File::open(&root)?;
        Ok(Self { root, directory })
    }
    fn path(&self, descriptor: &DatasetDescriptor) -> PathBuf {
        self.root.join(format!("{}.json", descriptor.fingerprint()))
    }
    fn read_file(&self, expected: &DatasetDescriptor) -> Result<(File, Vec<u8>), Error> {
        let path = self.path(expected);
        if !fs::symlink_metadata(&path)?.file_type().is_file() {
            return Err(invalid(format!(
                "{}: descriptor artifact must be a regular file, not a link",
                path.display()
            )));
        }
        let mut file = File::open(&path)?;
        let metadata = file.metadata()?;
        let size = expected.bytes().len();
        if !metadata.is_file() || metadata.len() != size as u64 {
            return Err(invalid(format!(
                "{}: descriptor length differs from the admitted contract",
                path.display()
            )));
        }
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(size + 1)
            .map_err(|error| Error::Io(io::Error::other(error)))?;
        (&mut file).take(size as u64 + 1).read_to_end(&mut bytes)?;
        expected.verify_blob(expected.fingerprint(), &bytes)?;
        Ok((file, bytes))
    }
    /// Resolve only the identity admitted by the trusted dataset plan.
    /// Reads are bounded by that descriptor's exact length, plus one guard byte.
    pub fn read(&self, reference: &str, expected: &DatasetDescriptor) -> Result<Vec<u8>, Error> {
        if reference != expected.fingerprint() {
            return Err(invalid(
                "descriptor reference differs from the admitted dataset",
            ));
        }
        self.read_file(expected).map(|(_, bytes)| bytes)
    }
    fn existing(&self, descriptor: &DatasetDescriptor) -> Result<Publication, Error> {
        let (file, _) = self.read_file(descriptor)?;
        file.sync_all()?;
        self.directory.sync_all()?;
        Ok(Publication::AlreadyPresent)
    }
    fn temporary(&self) -> Result<(Temporary, File), Error> {
        for _ in 0..TEMP_ATTEMPTS {
            let path = self.root.join(format!(
                ".ecspect-descriptor-{}-{}.tmp",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match File::options().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok((Temporary(path), file)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
        }
        Err(invalid(
            "descriptor temporary-name collision budget exceeded",
        ))
    }
    /// Install complete immutable bytes once and confirm file/directory syncing.
    ///
    /// An I/O error may occur after installation. Retrying the same admitted
    /// descriptor is idempotent; an existing corrupt/conflicting entry is refused.
    /// Existing entries are never replaced, including after a failed publication.
    pub fn publish(&self, descriptor: &DatasetDescriptor) -> Result<Publication, Error> {
        let destination = self.path(descriptor);
        match fs::symlink_metadata(&destination) {
            Ok(_) => return self.existing(descriptor),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        let (temporary, mut file) = self.temporary()?;
        file.write_all(descriptor.bytes())?;
        file.sync_all()?;
        let created = match fs::hard_link(&temporary.0, &destination) {
            Ok(()) => true,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => false,
            Err(error) => return Err(error.into()),
        };
        fs::remove_file(&temporary.0)?;
        if created {
            self.directory.sync_all()?;
            Ok(Publication::Created)
        } else {
            self.existing(descriptor)
        }
    }
}
