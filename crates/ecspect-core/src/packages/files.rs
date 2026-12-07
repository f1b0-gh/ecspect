use super::invalid;
use crate::Error;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    path::{Component, Path},
};

pub(super) const METADATA_BYTES: usize = 512 * 1024;
pub(super) const FILE_BYTES: usize = 16 * 1024 * 1024;
pub(super) const TOTAL_BYTES: usize = 128 * 1024 * 1024;
pub(super) const FILE_COUNT: usize = 8192;

pub(crate) fn relative(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 4096
        && !value
            .chars()
            .any(|c| c.is_control() || matches!(c, '\\' | ':' | '%'))
        && value
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != "..")
        && Path::new(value)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}
pub(super) fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
pub(super) fn no_links(path: &Path) -> Result<(), Error> {
    for ancestor in path.ancestors().filter(|p| !p.as_os_str().is_empty()) {
        if fs::symlink_metadata(ancestor)?.file_type().is_symlink() {
            return Err(invalid(format!(
                "package input symlink refused: {}",
                ancestor.display()
            )));
        }
    }
    Ok(())
}
pub(crate) fn read(path: &Path, limit: usize) -> Result<Vec<u8>, Error> {
    (|| {
        no_links(path)?;
        let metadata = fs::symlink_metadata(path)?;
        if !metadata.is_file() || metadata.len() > limit as u64 {
            return Err(invalid("regular package file within byte budget required"));
        }
        let mut bytes = Vec::new();
        fs::File::open(path)?
            .take(limit as u64 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > limit {
            return Err(invalid("package file byte budget exceeded"));
        }
        Ok(bytes)
    })()
    .map_err(|source| Error::Definition {
        id: format!("package input {}", path.display()),
        source: Box::new(source),
    })
}
pub(super) fn names(root: &Path) -> Result<BTreeSet<String>, Error> {
    fn walk(
        root: &Path,
        dir: &Path,
        depth: usize,
        out: &mut BTreeSet<String>,
        nodes: &mut usize,
    ) -> Result<(), Error> {
        *nodes += 1;
        if depth > 64 || *nodes > 2 * FILE_COUNT + 1 {
            return Err(invalid("package directory budget exceeded"));
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_symlink() || (!kind.is_file() && !kind.is_dir()) {
                return Err(invalid(
                    "package inventory must contain only regular files and directories",
                ));
            }
            let path = entry.path();
            let name = path
                .strip_prefix(root)
                .ok()
                .and_then(|p| p.to_str())
                .filter(|s| relative(s))
                .ok_or_else(|| invalid("safe UTF-8 package-relative path required"))?;
            if kind.is_dir() {
                walk(root, &path, depth + 1, out, nodes)?;
            } else {
                if out.len() > FILE_COUNT {
                    return Err(invalid("package inventory file budget exceeded"));
                }
                out.insert(name.into());
            }
        }
        Ok(())
    }
    no_links(root)?;
    let mut names = BTreeSet::new();
    walk(root, root, 0, &mut names, &mut 0)?;
    Ok(names)
}
