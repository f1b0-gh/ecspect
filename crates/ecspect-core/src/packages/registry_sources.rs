//! Registered trusted Nickel uses a captured import closure, never live imports.
use super::{capture, compose, files, imports, invalid, staging::Stage};
use crate::{Error, snapshot::Snapshot};
use serde::de::DeserializeOwned;
use std::{collections::BTreeMap, path::Path};

// Registry metadata remains small. These are capture/admission bounds, not an
// interpreter CPU or memory sandbox; Nickel authoring is trusted local code.
const FILE_BYTES: usize = 256 * 1024;
const TOTAL_BYTES: usize = 1024 * 1024;
const FILE_COUNT: usize = 64;

pub(crate) fn decode<T: DeserializeOwned>(
    root: &Path,
    before: &Snapshot,
    entry: &str,
    bytes: &[u8],
) -> Result<T, Error> {
    if !files::relative(entry)
        || !entry.ends_with(".ncl")
        || bytes.len() > FILE_BYTES
        || before.files.get(entry) != Some(&files::hash(bytes))
    {
        return Err(invalid(
            "registered declaration source differs or exceeds bounds",
        ));
    }
    let references = imports::references(entry, bytes, 100_000)?;
    if references.is_empty() {
        // Preserve standalone admission and avoid scratch I/O for literal sources.
        return capture::metadata(bytes);
    }
    let mut pending = references;
    let mut payload = BTreeMap::from([(entry.to_owned(), bytes.to_vec())]);
    let mut total = bytes.len();
    while let Some(name) = pending.pop_first() {
        if payload.contains_key(&name) {
            continue;
        }
        if payload.len() >= FILE_COUNT {
            return Err(invalid("registry import file budget exceeded"));
        }
        let expected = before
            .files
            .get(&name)
            .ok_or_else(|| invalid("registry import outside captured snapshot"))?;
        let remaining = TOTAL_BYTES
            .checked_sub(total)
            .ok_or_else(|| invalid("registry import byte budget exceeded"))?;
        let content = files::read(&root.join(&name), FILE_BYTES.min(remaining))?;
        if files::hash(&content) != *expected {
            return Err(invalid("registry import source changed during capture"));
        }
        total += content.len();
        pending.extend(imports::references(&name, &content, 100_000)?);
        payload.insert(name, content);
    }
    // Check cycles and closure before executing even a lazy or unexported term.
    imports::check(&payload)?;
    let root = root.canonicalize()?;
    let stage = Stage::temporary(&[&root])?;
    for (name, content) in payload {
        compose::write(&stage.root, &name, &content)?;
    }
    let value = crate::evaluate(&stage.root.join(entry), None)?;
    crate::validation::selection::source_hash(&value)?;
    Ok(serde_json::from_value(value)?)
}

#[cfg(test)]
mod tests;
