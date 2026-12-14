//! Bounded files in a host-owned immutable namespace; this is not data admission.
//! The host prevents outside directory/file replacement. Hard links and directory
//! syncing are required. Any error after installation needs explicit reconciliation.
mod batch;
pub(super) use batch::BatchStage;
use ecspect_core::Error;
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
const TEMP_ATTEMPTS: usize = 64;
const TEMP_PREFIX: &str = ".ecspect-parquet-";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileInfo {
    pub bytes: u64,
}
pub struct LocalFiles {
    root: PathBuf,
    directory: File,
    max_bytes: u64,
}
pub struct LimitedWriter<'a> {
    file: &'a mut File,
    written: u64,
    limit: u64,
    failed: Option<(io::ErrorKind, Option<i32>)>,
}
impl LimitedWriter<'_> {
    fn previous(&self) -> Option<io::Error> {
        self.failed.map(|(kind, raw)| {
            raw.map_or_else(
                || io::Error::new(kind, "previous bounded-file write failed"),
                io::Error::from_raw_os_error,
            )
        })
    }
    fn failure(&mut self, error: io::Error) -> io::Error {
        self.failed = Some((error.kind(), error.raw_os_error()));
        error
    }
}
impl Write for LimitedWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if let Some(error) = self.previous() {
            return Err(error);
        }
        // The configured ceiling fits usize even on 32-bit targets.
        if bytes.len() > (self.limit - self.written) as usize {
            return Err(self.failure(io::Error::new(
                io::ErrorKind::InvalidData,
                "analytical file byte limit exceeded",
            )));
        }
        // A transient interruption has written no bytes. Retrying here avoids
        // making it sticky: Write::write_all otherwise retries forever in memory.
        let result = loop {
            match self.file.write(bytes) {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                result => break result,
            }
        };
        match result {
            Ok(0) if !bytes.is_empty() => Err(self.failure(io::Error::new(
                io::ErrorKind::WriteZero,
                "analytical file write made no progress",
            ))),
            Ok(count) => {
                self.written += count as u64;
                Ok(count)
            }
            Err(error) => Err(self.failure(error)),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        if let Some(error) = self.previous() {
            return Err(error);
        }
        loop {
            match self.file.flush() {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                result => return result.map_err(|error| self.failure(error)),
            }
        }
    }
}
struct Temporary {
    path: PathBuf,
    armed: bool,
}
impl Temporary {
    fn remove(mut self) -> Result<(), Error> {
        fs::remove_file(&self.path)?;
        self.armed = false;
        Ok(())
    }
}
impl Drop for Temporary {
    fn drop(&mut self) {
        if self.armed {
            // Only the entry exclusively created by this publication is owned.
            let _ = fs::remove_file(&self.path);
        }
    }
}
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
impl LocalFiles {
    pub const MAX_BYTES: u64 = 256 * 1024 * 1024;
    pub fn open(root: &Path, max_bytes: u64) -> Result<Self, Error> {
        if max_bytes == 0 || max_bytes > Self::MAX_BYTES {
            return Err(invalid("invalid analytical file byte limit"));
        }
        if root.components().any(|c| c == Component::ParentDir) {
            return Err(invalid("storage root contains parent traversal"));
        }
        let root = std::path::absolute(root)?;
        for ancestor in root.ancestors() {
            if !fs::symlink_metadata(ancestor)?.file_type().is_dir() {
                return Err(invalid(format!(
                    "{}: storage path must contain directories, not links",
                    ancestor.display()
                )));
            }
        }
        let root = root.canonicalize()?;
        let directory = File::open(&root)?;
        if !directory.metadata()?.is_dir() {
            return Err(invalid("storage root is not a directory"));
        }
        Ok(Self {
            root,
            directory,
            max_bytes,
        })
    }
    fn path(&self, name: &str) -> Result<PathBuf, Error> {
        let mut parts = Path::new(name).components();
        if name.is_empty()
            || name.len() > 255
            || name.starts_with(TEMP_PREFIX)
            || !matches!(parts.next(), Some(Component::Normal(_)))
            || parts.next().is_some()
        {
            return Err(invalid(
                "storage name must be one nonreserved path component",
            ));
        }
        Ok(self.root.join(name))
    }
    fn temporary(&self) -> Result<(Temporary, File), Error> {
        for _ in 0..TEMP_ATTEMPTS {
            let path = self.root.join(format!(
                "{TEMP_PREFIX}{}-{}.tmp",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match File::options().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok((Temporary { path, armed: true }, file)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
        }
        Err(invalid(
            "analytical temporary-name collision limit exceeded",
        ))
    }
    /// Encode bounded bytes, then install once. Existing files are never replaced.
    /// An error can occur after installation; use verified confirm for recovery.
    pub fn publish<F>(&self, name: &str, encode: F) -> Result<FileInfo, Error>
    where
        F: FnOnce(&mut LimitedWriter<'_>) -> Result<(), Error>,
    {
        let destination = self.path(name)?;
        match fs::symlink_metadata(&destination) {
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "analytical file already exists",
                )
                .into());
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        let (temporary, mut file) = self.temporary()?;
        let written = {
            let mut writer = LimitedWriter {
                file: &mut file,
                written: 0,
                limit: self.max_bytes,
                failed: None,
            };
            encode(&mut writer)?;
            writer.flush()?;
            writer.written
        };
        if written == 0 || file.metadata()?.len() != written {
            return Err(invalid("empty or inconsistent analytical file output"));
        }
        file.sync_all()?;
        fs::hard_link(&temporary.path, destination)?;
        temporary.remove()?;
        self.directory.sync_all()?;
        Ok(FileInfo { bytes: written })
    }
    /// Open immutable regular bytes under the configured length bound.
    /// Format, descriptor, selected dataset and decoded-size checks are external.
    pub fn read(&self, name: &str) -> Result<File, Error> {
        let path = self.path(name)?;
        if !fs::symlink_metadata(&path)?.file_type().is_file() {
            return Err(invalid(
                "analytical artifact must be a regular file, not a link",
            ));
        }
        let file = File::open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.len() == 0 || metadata.len() > self.max_bytes {
            return Err(invalid(
                "analytical artifact is nonregular, empty or oversized",
            ));
        }
        Ok(file)
    }
    /// Reconcile an existing immutable artifact using the caller's trusted check.
    /// Storage confirmation alone is not proof of native event/descriptor identity.
    pub fn confirm<F>(&self, name: &str, verify: F) -> Result<FileInfo, Error>
    where
        F: FnOnce(&mut File) -> Result<(), Error>,
    {
        let mut file = self.read(name)?;
        let bytes = file.metadata()?.len();
        verify(&mut file)?;
        if file.metadata()?.len() != bytes {
            return Err(invalid("analytical artifact changed during confirmation"));
        }
        file.sync_all()?;
        self.directory.sync_all()?;
        Ok(FileInfo { bytes })
    }
}
