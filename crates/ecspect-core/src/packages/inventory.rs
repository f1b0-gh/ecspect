//! Exact bounded inventory of a composed root, including empty directories.
use super::{files, invalid};
use crate::Error;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
pub(super) const RECEIPT: &str = "composition/receipt.json";
const MAX_FILES: usize = 80_000;
const MAX_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Inventory {
    pub files: BTreeMap<String, String>,
    pub directories: BTreeSet<String>,
    pub bytes: u64,
}
impl Inventory {
    pub fn check(&self) -> Result<(), Error> {
        if self.files.is_empty()
            || self.files.len() > MAX_FILES
            || self.directories.len() > 2 * MAX_FILES
            || self.bytes > MAX_BYTES
            || self.files.contains_key(RECEIPT)
            || self
                .files
                .iter()
                .any(|(p, h)| !files::relative(p) || !super::contract::sha(h))
            || self
                .directories
                .iter()
                .any(|p| !files::relative(p) || self.files.contains_key(p))
        {
            return Err(invalid("invalid composition output inventory"));
        }
        Ok(())
    }
    pub fn capture(root: &Path) -> Result<Self, Error> {
        fn walk(root: &Path, dir: &Path, depth: usize, out: &mut Inventory) -> Result<(), Error> {
            if depth > 128 {
                return Err(invalid("composition directory depth exceeded"));
            }
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                let kind = entry.file_type()?;
                let name = path
                    .strip_prefix(root)
                    .ok()
                    .and_then(Path::to_str)
                    .filter(|p| files::relative(p))
                    .ok_or_else(|| invalid("nonportable composition path"))?
                    .to_owned();
                if kind.is_symlink() || (!kind.is_dir() && !kind.is_file()) {
                    return Err(invalid("composition symlink or special file refused"));
                }
                if kind.is_dir() {
                    if out.directories.len() >= 2 * MAX_FILES {
                        return Err(invalid("composition directory count exceeded"));
                    }
                    out.directories.insert(name);
                    walk(root, &path, depth + 1, out)?;
                } else if name != RECEIPT {
                    if out.files.len() >= MAX_FILES {
                        return Err(invalid("composition file count exceeded"));
                    }
                    let bytes = files::read(&path, files::FILE_BYTES)?;
                    out.bytes = out
                        .bytes
                        .checked_add(bytes.len() as u64)
                        .ok_or_else(|| invalid("composition byte count overflow"))?;
                    if out.bytes > MAX_BYTES {
                        return Err(invalid("composition byte budget exceeded"));
                    }
                    out.files.insert(name, files::hash(&bytes));
                }
            }
            Ok(())
        }
        files::no_links(root)?;
        let mut out = Self {
            files: BTreeMap::new(),
            directories: BTreeSet::new(),
            bytes: 0,
        };
        walk(root, root, 0, &mut out)?;
        out.check()?;
        Ok(out)
    }
}
