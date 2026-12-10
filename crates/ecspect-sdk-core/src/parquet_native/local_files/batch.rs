//! Install every staged part under one immutable append identity.
use super::{LocalFiles, NEXT, TEMP_ATTEMPTS, TEMP_PREFIX, invalid};
use ecspect_core::Error;
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};

pub struct BatchStage<'a> {
    parent: &'a LocalFiles,
    destination: PathBuf,
    files: LocalFiles,
    installed: bool,
}
impl<'a> BatchStage<'a> {
    pub fn new(parent: &'a LocalFiles, name: &str) -> Result<Self, Error> {
        if !cfg!(target_os = "linux") {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "native Parquet batch publication requires Linux no-replace rename",
            )
            .into());
        }
        let destination = parent.path(name)?;
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt;
            let mut private = builder;
            private.mode(0o700);
            private
        };
        for _ in 0..TEMP_ATTEMPTS {
            let path = parent.root.join(format!(
                "{TEMP_PREFIX}batch-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed),
            ));
            match builder.create(&path) {
                Ok(()) => {
                    let files = LocalFiles::open(&path, parent.max_bytes).inspect_err(|_| {
                        let _ = fs::remove_dir(&path);
                    })?;
                    return Ok(Self {
                        parent,
                        destination,
                        files,
                        installed: false,
                    });
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error.into()),
            }
        }
        Err(invalid("native Parquet batch staging name limit exceeded"))
    }
    pub fn files(&self) -> &LocalFiles {
        &self.files
    }
    pub fn install(mut self, parts: &[String]) -> Result<(), Error> {
        match rename_new(&self.files.root, &self.destination) {
            Ok(()) => self.installed = true,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                self.confirm(parts)?;
                fs::remove_dir_all(&self.files.root)?;
                self.installed = true;
            }
            Err(error) => return Err(error.into()),
        }
        self.parent.directory.sync_all()?;
        Ok(())
    }
    fn confirm(&self, parts: &[String]) -> Result<(), Error> {
        let existing = LocalFiles::open(&self.destination, self.parent.max_bytes)?;
        // Every expected file is checked below. One extra entry, including an
        // unrecognized file or directory, changes the identity of this append.
        for (index, entry) in fs::read_dir(&existing.root)?.enumerate() {
            entry?;
            if index >= parts.len() {
                return Err(invalid("existing Parquet append contains extra parts"));
            }
        }
        for name in parts {
            let mut staged = self.files.read(name)?;
            existing.confirm(name, |published| compare(&mut staged, published))?;
        }
        Ok(())
    }
}
impl Drop for BatchStage<'_> {
    fn drop(&mut self) {
        if !self.installed {
            let _ = fs::remove_dir_all(&self.files.root);
        }
    }
}

fn compare(left: &mut fs::File, right: &mut fs::File) -> Result<(), Error> {
    let mut remaining = left.metadata()?.len();
    if remaining != right.metadata()?.len() {
        return Err(invalid("existing Parquet part has different length"));
    }
    let mut a = [0; 8192];
    let mut b = [0; 8192];
    while remaining > 0 {
        let count = remaining.min(a.len() as u64) as usize;
        left.read_exact(&mut a[..count])?;
        right.read_exact(&mut b[..count])?;
        if a[..count] != b[..count] {
            return Err(invalid("existing Parquet part has different contents"));
        }
        remaining -= count as u64;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn rename_new(source: &Path, destination: &Path) -> io::Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    renameat_with(CWD, source, CWD, destination, RenameFlags::NOREPLACE)?;
    Ok(())
}
#[cfg(not(target_os = "linux"))]
fn rename_new(_source: &Path, _destination: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "native Parquet batch publication requires Linux no-replace rename",
    ))
}
