use super::{
    CapturedPackage, PackageIdentity, PackageSet,
    contract::{Manifest, Plan},
    files, imports, invalid,
};
use crate::{
    Error,
    catalogue::{Catalogue, Kind},
    dataset::Release,
    snapshot,
};
use nickel_lang_parser::lexer::{Lexer, NormalToken, Token};
use serde::de::DeserializeOwned;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub(crate) fn metadata<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, Error> {
    let text = std::str::from_utf8(bytes)
        .map_err(|e| invalid(format!("package metadata must be UTF-8: {e}")))?;
    for (count, token) in Lexer::new(text).enumerate() {
        if count > 100_000 {
            return Err(invalid("package metadata token budget exceeded"));
        }
        let (_, token, _) =
            token.map_err(|e| invalid(format!("invalid Nickel package metadata: {e:?}")))?;
        if matches!(token, Token::Normal(NormalToken::Import)) {
            return Err(invalid("package plan and manifest metadata cannot import"));
        }
    }
    let value = crate::evaluate_expression(text)?;
    // Reuse the supported evaluated-value byte/node/depth boundary.
    crate::validation::selection::source_hash(&value)?;
    Ok(serde_json::from_value(value)?)
}

fn dependencies(packages: &[CapturedPackage]) -> Result<(), Error> {
    let by_id: BTreeMap<_, _> = packages
        .iter()
        .map(|p| (p.identity.id.as_str(), p))
        .collect();
    for package in packages {
        for dependency in &package.manifest.dependencies {
            let selected = by_id.get(dependency.id.as_str()).ok_or_else(|| {
                invalid(format!(
                    "package {}: missing explicitly selected dependency {}",
                    package.identity.id, dependency.id
                ))
            })?;
            if dependency.version != selected.identity.version
                || dependency.manifest_sha256 != selected.identity.manifest_sha256
            {
                return Err(invalid(format!(
                    "package {}: dependency {} version or manifest hash differs",
                    package.identity.id, dependency.id
                )));
            }
        }
    }
    fn visit<'a>(
        id: &'a str,
        by_id: &BTreeMap<&'a str, &'a CapturedPackage>,
        active: &mut BTreeSet<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> Result<(), Error> {
        if done.contains(id) {
            return Ok(());
        }
        if !active.insert(id) {
            return Err(invalid("package dependency cycle"));
        }
        let package = by_id
            .get(id)
            .ok_or_else(|| invalid("missing package dependency"))?;
        for dependency in &package.manifest.dependencies {
            visit(&dependency.id, by_id, active, done)?;
        }
        active.remove(id);
        done.insert(id);
        Ok(())
    }
    let mut active = BTreeSet::new();
    let mut done = BTreeSet::new();
    for id in by_id.keys() {
        visit(id, &by_id, &mut active, &mut done)?;
    }
    Ok(())
}

pub(super) fn capture(base: &Catalogue, plan_path: &Path) -> Result<PackageSet, Error> {
    if plan_path.extension().and_then(|s| s.to_str()) != Some("ncl") {
        return Err(invalid("Nickel package plan required"));
    }
    let plan_bytes = files::read(plan_path, files::METADATA_BYTES)?;
    let plan: Plan = metadata(&plan_bytes)?;
    plan.check()?;
    let root = base.repository_root()?;
    let before = snapshot::capture(root)?;
    if before.sha256 != plan.base_sha256 {
        return Err(invalid("package plan base snapshot differs"));
    }
    crate::compatibility::Compatibility::check_root(root)?;
    let fresh = Catalogue::load(root)?;
    let entry = fresh
        .entry(&plan.base_release)
        .filter(|e| e.kind == Kind::Release)
        .ok_or_else(|| invalid("package plan base release is unknown or wrong kind"))?;
    let release: Release = serde_json::from_value(fresh.definition(&entry.id)?)?;
    release.check()?;
    if release.version() != plan.base_catalogue_version {
        return Err(invalid("package plan base release version differs"));
    }
    let directory = plan_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut packages = Vec::new();
    let mut identities = BTreeSet::new();
    let mut file_count = 0_usize;
    let mut total = plan_bytes.len();
    for selected in &plan.packages {
        let captured = (|| {
            let path = directory.join(&selected.manifest);
            let bytes = files::read(&path, files::METADATA_BYTES)?;
            if files::hash(&bytes) != selected.sha256 {
                return Err(invalid("selected manifest hash differs"));
            }
            let manifest: Manifest = metadata(&bytes)?;
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| invalid("manifest filename required"))?;
            manifest.check(&release, name)?;
            if !identities.insert(manifest.id.clone()) {
                return Err(invalid("duplicate package identity"));
            }
            let parent = path
                .parent()
                .ok_or_else(|| invalid("package directory required"))?;
            let expected: BTreeSet<_> = manifest
                .files
                .keys()
                .cloned()
                .chain(std::iter::once(name.to_owned()))
                .collect();
            if files::names(parent)? != expected {
                return Err(invalid("package input inventory differs"));
            }
            total = total
                .checked_add(bytes.len())
                .ok_or_else(|| invalid("package byte count overflow"))?;
            let mut payload = BTreeMap::new();
            for (name, file) in &manifest.files {
                file_count += 1;
                if file_count > files::FILE_COUNT {
                    return Err(invalid("package batch file budget exceeded"));
                }
                let remaining = files::TOTAL_BYTES
                    .checked_sub(total)
                    .ok_or_else(|| invalid("package batch byte budget exceeded"))?;
                let content = files::read(&parent.join(name), files::FILE_BYTES.min(remaining))?;
                if files::hash(&content) != file.sha256 {
                    return Err(invalid(format!("package payload hash differs: {name}")));
                }
                total += content.len();
                payload.insert(name.clone(), content);
            }
            if files::read(&path, files::METADATA_BYTES)? != bytes
                || files::names(parent)? != expected
            {
                return Err(invalid("package sources changed during capture"));
            }
            for (name, file) in &manifest.files {
                if files::hash(&files::read(&parent.join(name), files::FILE_BYTES)?) != file.sha256
                {
                    return Err(invalid("package payload changed during capture"));
                }
            }
            imports::check(&payload)?;
            Ok(CapturedPackage {
                identity: PackageIdentity {
                    id: manifest.id.clone(),
                    version: manifest.version.clone(),
                    maintainer: manifest.maintainer.clone(),
                    manifest_sha256: selected.sha256.clone(),
                },
                manifest,
                manifest_source: bytes,
                files: payload,
            })
        })()
        .map_err(|source| Error::Definition {
            id: format!("package {}", selected.manifest),
            source: Box::new(source),
        })?;
        packages.push(captured);
    }
    packages.sort_by(|a, b| a.identity.id.cmp(&b.identity.id));
    dependencies(&packages)?;
    if files::read(plan_path, files::METADATA_BYTES)? != plan_bytes
        || snapshot::capture(root)? != before
    {
        return Err(invalid("package plan or base changed during capture"));
    }
    Ok(PackageSet {
        base: before,
        plan,
        packages,
    })
}
