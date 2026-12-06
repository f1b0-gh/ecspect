use super::{
    Composition, PackageDeprecation, PackageSet, admission, files, imports, invalid,
    inventory::{Inventory, RECEIPT},
    projection,
    receipt::Receipt,
    staging::Stage,
};
use crate::{Error, catalogue::Catalogue, snapshot};
use serde_json::json;
use std::{collections::BTreeMap, fs, path::Path};

pub(super) fn write(root: &Path, relative: &str, bytes: &[u8]) -> Result<(), Error> {
    if !files::relative(relative) {
        return Err(invalid("invalid retained source path"));
    }
    let path = root.join(relative);
    let parent = path
        .parent()
        .ok_or_else(|| invalid("source parent missing"))?;
    fs::create_dir_all(parent)?;
    fs::write(path, bytes)?;
    Ok(())
}

/// Compose an immutable candidate from a pinned base and captured package inputs.
/// All work precedes no-replace publication; a failed admission leaves no output.
/// Parents and source directories must remain stable trusted local namespaces.
/// The current atomic publication implementation requires Linux; crash durability
/// and verification/replay qualification are separate from this operation.
pub fn prepare(base: &Path, plan: &Path, output: &Path) -> Result<Composition, Error> {
    files::no_links(base)?;
    let base = base.canonicalize()?;
    let acquisition = plan
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?;
    let stage = Stage::new(output, &[&base, &acquisition])?;
    let result = build(&base, plan, &stage.root)?;
    stage.publish()?;
    Ok(result)
}

/// Build only inside an owned empty workspace. Publication is a separate step.
pub(super) fn build(base: &Path, plan: &Path, root: &Path) -> Result<Composition, Error> {
    let before = snapshot::capture(base)?;
    // Snapshot consumers require these source areas even when an area is empty.
    for area in ["catalogue", "reference", "correspondences"] {
        fs::create_dir_all(root.join(area))?;
    }
    let mut originals = BTreeMap::new();
    let mut total = 0_usize;
    if before.files.len() > 65_536 || base.join("composition").try_exists()? {
        return Err(invalid(
            "unsupported base inventory or already composed base",
        ));
    }
    for (name, digest) in &before.files {
        if name.starts_with("catalogue/packages/") {
            return Err(invalid("reserved package destination in base"));
        }
        let bytes = files::read(&base.join(name), files::FILE_BYTES)?;
        total = total
            .checked_add(bytes.len())
            .ok_or_else(|| invalid("base byte count overflow"))?;
        if total > 256 * 1024 * 1024 || files::hash(&bytes) != *digest {
            return Err(invalid("base changed or exceeds composition byte budget"));
        }
        write(root, name, &bytes)?;
        originals.insert(name.clone(), bytes);
    }
    imports::check_base(&originals)?;
    // Evaluate only the captured, closed base, never uncaptured imports in the
    // original tree. The package plan remains tied to this exact base snapshot.
    let catalogue = Catalogue::load(root)?;
    let captured = PackageSet::capture(&catalogue, plan)?;
    if captured.base != before {
        return Err(invalid("staged base snapshot differs"));
    }
    // Keep only the replaced source originals; unchanged base files serve replay.
    let release = catalogue
        .entry(&captured.plan.base_release)
        .ok_or_else(|| invalid("base release missing"))?;
    let release_path = format!(
        "catalogue/{}",
        release
            .module
            .to_str()
            .ok_or_else(|| invalid("non UTF-8 release path"))?
    );
    for (source, target) in [
        ("catalogue/manifest.ncl", "composition/base-manifest.ncl"),
        (release_path.as_str(), "composition/base-release.ncl"),
    ] {
        write(
            root,
            target,
            originals
                .get(source)
                .ok_or_else(|| invalid("retained base source missing"))?,
        )?;
    }
    drop(originals);
    let mut manifest = crate::evaluate(&root.join("catalogue/manifest.ncl"), None)?;
    let entries = manifest
        .get_mut("entries")
        .and_then(|v| v.as_array_mut())
        .ok_or_else(|| invalid("manifest entries missing"))?;
    let mut owners = BTreeMap::new();
    for package in &captured.packages {
        let prefix = format!("catalogue/packages/{}", package.identity.id);
        write(
            root,
            &format!("{prefix}/manifest.ncl"),
            &package.manifest_source,
        )?;
        for (name, bytes) in &package.files {
            write(root, &format!("{prefix}/sources/{name}"), bytes)?;
            if let Some(entry) = package
                .manifest
                .files
                .get(name)
                .and_then(|f| f.entry.as_ref())
            {
                if catalogue.entry(&entry.id).is_some()
                    || owners
                        .insert(entry.id.clone(), package.identity.id.clone())
                        .is_some()
                {
                    return Err(invalid(format!("package entry collides: {}", entry.id)));
                }
                entries.push(json!({"id":entry.id,"kind":entry.kind,"module":format!("packages/{}/sources/{name}",package.identity.id)}));
            }
        }
    }
    write(
        root,
        "catalogue/manifest.ncl",
        &projection::nickel(&manifest)?,
    )?;
    let mut release = crate::evaluate(&root.join(&release_path), None)?;
    release["version"] = json!(captured.plan.catalogue_version);
    release["predecessor"] = json!(captured.plan.base_catalogue_version);
    release["stage"] = json!("candidate");
    release["alignment"] = json!("in_progress");
    release["notes"]["compatibility"] = json!({"status":"unassessed","detail":"Additive packages admitted structurally; conversion semantics remain to be qualified."});
    let changes = release["notes"]["changes"]
        .as_array_mut()
        .ok_or_else(|| invalid("release changes missing"))?;
    changes.push(json!(
        "Compose explicitly pinned Nickel packages; original declarations retained for replay."
    ));
    let checked: crate::dataset::Release = serde_json::from_value(release.clone())?;
    checked.check()?;
    write(root, &release_path, &projection::nickel(&release)?)?;
    let candidate = Catalogue::load(root)?;
    let ownership = admission::check(&candidate, &captured, &owners)?;
    if snapshot::capture(base)? != captured.base {
        return Err(invalid("base changed during composition"));
    }
    let deprecations = captured
        .packages
        .iter()
        .flat_map(|p| {
            p.manifest.deprecations.iter().map(|d| PackageDeprecation {
                package: p.identity.id.clone(),
                declaration: d.clone(),
            })
        })
        .collect();
    let mut result = Composition {
        receipt: Receipt {
            format_version: 1,
            base: captured.base,
            base_release: captured.plan.base_release,
            base_release_module: release_path,
            base_catalogue_version: captured.plan.base_catalogue_version,
            catalogue_version: captured.plan.catalogue_version,
            packages: captured.packages.into_iter().map(|p| p.identity).collect(),
            ownership,
            deprecations,
            outputs: Inventory::capture(root)?,
        },
        source_receipt_sha256: String::new(),
    };
    result.source_receipt_sha256 = result.fingerprint()?;
    write(root, RECEIPT, &result.bytes()?)?;
    Ok(result)
}
