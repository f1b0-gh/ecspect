use super::{ConversionPlan, Error, OcsfRelease, Preparation, hash, invalid};
use crate::{
    catalogue::Catalogue,
    packages::{capture, files},
    snapshot,
};
use serde::Deserialize;
use std::{collections::BTreeSet, path::Path};

// The registry indexes the entire corpus. Each declaration retains its own limit.
const REGISTRY_BYTES: usize = 512 * 1024;
const DECLARATION_BYTES: usize = 256 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format_version: u32,
    entries: Vec<Entry>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Entry {
    pub id: String,
    pub file: String,
}

/// Internal audit batches; every binding is fully admitted before reading the next.
/// No partially compiled vector escapes a refusal, including final source drift.
pub(crate) fn load_many(catalogue: &Catalogue, ids: &[&str]) -> Result<Vec<ConversionPlan>, Error> {
    load_many_for_release(catalogue, ids, OcsfRelease::V1_9_0)
}

pub(crate) fn load_many_for_release(
    catalogue: &Catalogue,
    ids: &[&str],
    release: OcsfRelease,
) -> Result<Vec<ConversionPlan>, Error> {
    if ids.is_empty() || ids.len() > 4 || ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
        return Err(invalid(
            "between 1 and 4 unique conversion registry IDs required",
        ));
    }
    if ids
        .iter()
        .any(|id| id.is_empty() || id.len() > 256 || id.chars().any(char::is_control))
    {
        return Err(invalid("invalid conversion registry ID"));
    }
    let root = catalogue.repository_root()?;
    let before = snapshot::capture(root)?;
    let read = |relative: &str, limit: usize| -> Result<Vec<u8>, Error> {
        let bytes = files::read(&root.join(relative), limit)?;
        if before.files.get(relative) != Some(&hash(&bytes)) {
            return Err(invalid("conversion registry changed during loading"));
        }
        Ok(bytes)
    };
    let directory = release.registry_directory();
    let entries = decode_entries(&read(&format!("{directory}/manifest.ncl"), REGISTRY_BYTES)?)?;
    let mut declarations = ids.iter().map(|id| -> Result<_, Error> {
        let entry = entries
            .iter()
            .find(|entry| entry.id == *id)
            .ok_or_else(|| invalid("unknown conversion registry ID"))?;
        let path = format!("{directory}/{}", entry.file);
        let bytes = read(&path, DECLARATION_BYTES)?;
        let spec: super::contract::Spec =
            crate::packages::registry_sources::decode(root, &before, &path, &bytes)?;
        spec.check()?;
        Ok((*id, bytes, spec))
    });
    // Parse only the first declaration before loading a fresh catalogue.
    let first = declarations
        .next()
        .transpose()?
        .ok_or_else(|| invalid("missing conversion ID"))?;
    let fresh = Catalogue::load(root)?;
    let mut preparation = Preparation::new(&fresh, &before, release);
    let mut plans = Vec::with_capacity(ids.len());
    for declaration in std::iter::once(Ok(first)).chain(declarations) {
        let (id, bytes, spec) = declaration?;
        let plan = preparation.compile(&bytes, spec)?;
        if plan.identity().id != id || plan.identity().catalogue_sha256 != before.sha256 {
            return Err(invalid("conversion registry identity or catalogue differs"));
        }
        plans.push(plan);
    }
    preparation.check_sources()?;
    Ok(plans)
}

fn decode_entries(bytes: &[u8]) -> Result<Vec<Entry>, Error> {
    let manifest: Manifest = capture::metadata(bytes)?;
    if manifest.format_version != 1 || manifest.entries.len() > 4096 {
        return Err(invalid("unsupported conversion registry or bounds"));
    }
    let mut ids = BTreeSet::new();
    let mut paths = BTreeSet::new();
    for entry in &manifest.entries {
        if entry.id.is_empty()
            || entry.id.len() > 256
            || entry.id.chars().any(char::is_control)
            || !ids.insert(&entry.id)
            || !paths.insert(&entry.file)
            || !files::relative(&entry.file)
            || entry.file == "manifest.ncl"
            || Path::new(&entry.file).extension().and_then(|s| s.to_str()) != Some("ncl")
        {
            return Err(invalid("invalid or duplicate conversion registry entry"));
        }
    }
    Ok(manifest.entries)
}

pub(crate) fn list(catalogue: &Catalogue) -> Result<Vec<Entry>, Error> {
    list_for_release(catalogue, OcsfRelease::V1_9_0)
}

pub(crate) fn list_for_release(
    catalogue: &Catalogue,
    release: OcsfRelease,
) -> Result<Vec<Entry>, Error> {
    let path = catalogue
        .repository_root()?
        .join(release.registry_directory())
        .join("manifest.ncl");
    decode_entries(&files::read(&path, REGISTRY_BYTES)?)
}
