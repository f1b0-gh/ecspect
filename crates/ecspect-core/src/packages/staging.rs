//! Private staging and Linux no-replace publication; no writes to verified roots.
use super::{files, invalid};
use crate::Error;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);

pub(super) struct Stage {
    pub root: PathBuf,
    destination: Option<PathBuf>,
    published: bool,
}
impl Stage {
    pub fn new(output: &Path, protected: &[&Path]) -> Result<Self, Error> {
        let parent = output
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        files::no_links(parent)?;
        let parent = parent.canonicalize()?;
        let name = output
            .file_name()
            .ok_or_else(|| invalid("output filename required"))?;
        let output = parent.join(name);
        if protected.iter().any(|root| output.starts_with(root)) {
            return Err(invalid("composition output must be outside all inputs"));
        }
        match fs::symlink_metadata(&output) {
            Ok(_) => return Err(invalid("composition output already exists")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        let mut stage = Self::allocate(&parent)?;
        stage.destination = Some(output);
        Ok(stage)
    }
    /// The host may choose an existing scratch root; every invocation owns only
    /// its new private child. The default is a child of the OS temp root/ecspect.
    pub fn temporary(protected: &[&Path]) -> Result<Self, Error> {
        let root = std::env::var_os("ECSPECT_SCRATCH_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("ecspect"));
        let parent = root
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        files::no_links(parent)?;
        let canonical = parent.canonicalize()?.join(
            root.file_name()
                .ok_or_else(|| invalid("scratch root name required"))?,
        );
        if protected.iter().any(|p| canonical.starts_with(p)) {
            return Err(invalid("scratch root must be outside inputs and output"));
        }
        match fs::create_dir(&root) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
        files::no_links(&root)?;
        Self::allocate(&root.canonicalize()?)
    }
    pub fn destination(&self) -> Result<&Path, Error> {
        self.destination
            .as_deref()
            .ok_or_else(|| invalid("publication destination missing"))
    }
    fn allocate(parent: &Path) -> Result<Self, Error> {
        for _ in 0..64 {
            let root = parent.join(format!(
                ".ecspect-package-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let builder = fs::DirBuilder::new();
            #[cfg(unix)]
            let builder = {
                use std::os::unix::fs::DirBuilderExt;
                let mut configured = builder;
                configured.mode(0o700);
                configured
            };
            match builder.create(&root) {
                Ok(()) => {
                    return Ok(Self {
                        root,
                        destination: None,
                        published: false,
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e.into()),
            }
        }
        Err(invalid("cannot allocate private composition staging"))
    }
    pub fn publish(mut self) -> Result<(), Error> {
        let output = self
            .destination
            .as_ref()
            .ok_or_else(|| invalid("temporary workspace cannot be published"))?;
        rename(&self.root, output)?;
        self.published = true;
        Ok(())
    }
}
#[cfg(target_os = "linux")]
fn rename(source: &Path, output: &Path) -> Result<(), Error> {
    let parent = source
        .parent()
        .ok_or_else(|| invalid("staging parent missing"))?;
    let directory = fs::File::open(parent)?;
    let source = source
        .file_name()
        .ok_or_else(|| invalid("staging name missing"))?;
    let target = output
        .file_name()
        .ok_or_else(|| invalid("output name missing"))?;
    rustix::fs::renameat_with(
        &directory,
        source,
        &directory,
        target,
        rustix::fs::RenameFlags::NOREPLACE,
    )
    .map_err(std::io::Error::from)?;
    Ok(())
}
#[cfg(not(target_os = "linux"))]
fn rename(_source: &Path, _output: &Path) -> Result<(), Error> {
    Err(invalid(
        "atomic package publication is currently supported on Linux only",
    ))
}
impl Drop for Stage {
    fn drop(&mut self) {
        if !self.published {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_destination_is_never_replaced() -> Result<(), Error> {
        let run =
            std::env::var_os("ECSPECT_TEST_RUN").ok_or_else(|| invalid("test run required"))?;
        let output = PathBuf::from(run).join(format!(
            "late-output-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let stage = Stage::new(&output, &[])?;
        let temporary = stage.root.clone();
        fs::create_dir(&output)?;
        let outcome = stage.publish();
        assert!(outcome.is_err());
        assert!(output.is_dir());
        assert!(!temporary.exists());
        fs::remove_dir(output)?;
        Ok(())
    }
}
