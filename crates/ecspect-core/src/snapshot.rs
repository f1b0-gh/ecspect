//! Content identity for the maintained Nickel input set.
use crate::Error;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{BufReader, Read},
    path::{Path, PathBuf},
};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub sha256: String,
    pub files: BTreeMap<String, String>,
    pub bytes: u64,
}

fn gather(directory: &Path, paths: &mut Vec<PathBuf>) -> Result<(), Error> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            return Err(Error::Invalid(format!(
                "source symlink refused: {}",
                entry.path().display()
            )));
        }
        if kind.is_dir() {
            gather(&entry.path(), paths)?;
        } else if entry.path().extension().and_then(|s| s.to_str()) == Some("ncl") {
            if !kind.is_file() {
                return Err(Error::Invalid("non-regular Nickel source".into()));
            }
            paths.push(entry.path());
        }
    }
    Ok(())
}

pub fn capture(root: &Path) -> Result<Snapshot, Error> {
    let root = root.canonicalize()?;
    let mut paths = Vec::new();
    for area in ["catalogue", "reference", "correspondences"] {
        let path = root.join(area);
        if fs::symlink_metadata(&path)?.file_type().is_symlink() {
            return Err(Error::Invalid(format!("source directory symlink: {area}")));
        }
        gather(&path, &mut paths)?;
    }
    let embedded = root.join("crates/ecspect-core/reference");
    if embedded.symlink_metadata().is_ok() {
        if embedded.symlink_metadata()?.file_type().is_symlink() {
            return Err(Error::Invalid("embedded reference symlink".into()));
        }
        gather(&embedded, &mut paths)?;
    }
    paths.sort();
    if paths.is_empty() {
        return Err(Error::Invalid("empty Nickel source snapshot".into()));
    }
    let mut files = BTreeMap::new();
    let mut total = 0_u64;
    for path in paths {
        let relative = path
            .strip_prefix(&root)
            .map_err(|e| Error::Invalid(e.to_string()))?;
        let name = relative
            .iter()
            .map(|s| {
                s.to_str()
                    .filter(|s| !s.contains('\\'))
                    .ok_or_else(|| Error::Invalid("nonportable source filename".into()))
            })
            .collect::<Result<Vec<_>, _>>()?
            .join("/");
        let mut reader = BufReader::new(fs::File::open(&path)?);
        let mut digest = Sha256::new();
        let mut buffer = [0_u8; 16_384];
        loop {
            let bytes = reader.read(&mut buffer)?;
            if bytes == 0 {
                break;
            }
            digest.update(&buffer[..bytes]);
            total = total
                .checked_add(bytes as u64)
                .ok_or_else(|| Error::Invalid("source size overflow".into()))?;
        }
        files.insert(
            name,
            digest
                .finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
        );
    }
    let sha256 = Sha256::digest(serde_json::to_vec(&files)?)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(Snapshot {
        sha256,
        files,
        bytes: total,
    })
}
