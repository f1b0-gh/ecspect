//! Reconstruct independently from retained inputs; never trust derived projections.
use super::{
    Composition, capture, compose, contract::Manifest, files, invalid, projection, receipt::Input,
    staging::Stage,
};
use crate::{Error, snapshot};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn reconstruct(input: &Input, workspace: &Path) -> Result<(PathBuf, PathBuf), Error> {
    let base = workspace.join("base");
    for area in ["catalogue", "reference", "correspondences"] {
        fs::create_dir_all(base.join(area))?;
    }
    for (name, digest) in &input.receipt.base.files {
        let retained = if name == "catalogue/manifest.ncl" {
            "composition/base-manifest.ncl"
        } else if *name == input.receipt.base_release_module {
            "composition/base-release.ncl"
        } else {
            name
        };
        let bytes = input.read(retained, files::FILE_BYTES)?;
        if files::hash(&bytes) != *digest {
            return Err(invalid(format!(
                "retained base source hash differs: {name}"
            )));
        }
        compose::write(&base, name, &bytes)?;
    }
    if snapshot::capture(&base)? != input.receipt.base {
        return Err(invalid("reconstructed base snapshot differs"));
    }
    let acquisition = workspace.join("acquisition");
    fs::create_dir(&acquisition)?;
    let mut selections = Vec::new();
    for identity in &input.receipt.packages {
        let prefix = format!("catalogue/packages/{}", identity.id);
        let bytes = input.read(&format!("{prefix}/manifest.ncl"), files::METADATA_BYTES)?;
        if files::hash(&bytes) != identity.manifest_sha256 {
            return Err(invalid("retained package manifest hash differs"));
        }
        let manifest: Manifest = capture::metadata(&bytes)?;
        if manifest.id != identity.id
            || manifest.version != identity.version
            || manifest.maintainer != identity.maintainer
            || manifest.files.len() > files::FILE_COUNT
        {
            return Err(invalid("retained package identity differs"));
        }
        let manifest_name = (0..=files::FILE_COUNT)
            .map(|i| format!("_ecspect_retained_{i}.ncl"))
            .find(|candidate| {
                !manifest.files.keys().any(|p| {
                    p == candidate
                        || p.strip_prefix(candidate)
                            .is_some_and(|tail| tail.starts_with('/'))
                })
            })
            .ok_or_else(|| invalid("cannot allocate retained manifest name"))?;
        let package_root = acquisition.join(&identity.id);
        fs::create_dir(&package_root)?;
        compose::write(&package_root, &manifest_name, &bytes)?;
        for (name, file) in &manifest.files {
            if !files::relative(name) {
                return Err(invalid("invalid retained package source path"));
            }
            let bytes = input.read(&format!("{prefix}/sources/{name}"), files::FILE_BYTES)?;
            if files::hash(&bytes) != file.sha256 {
                return Err(invalid("retained package payload hash differs"));
            }
            compose::write(&package_root, name, &bytes)?;
        }
        selections.push(json!({"manifest":format!("{}/{manifest_name}",identity.id),"sha256":identity.manifest_sha256}));
    }
    let plan = json!({"format_version":1,"base_release":input.receipt.base_release,
        "base_catalogue_version":input.receipt.base_catalogue_version,"base_sha256":input.receipt.base.sha256,
        "catalogue_version":input.receipt.catalogue_version,"packages":selections});
    compose::write(&acquisition, "plan.ncl", &projection::nickel(&plan)?)?;
    Ok((base, acquisition.join("plan.ncl")))
}

fn rebuild(input: &Input, workspace: &Path, destination: &Path) -> Result<Composition, Error> {
    let (base, plan) = reconstruct(input, workspace)?;
    let mut rebuilt = compose::build(&base, &plan, destination)?;
    if rebuilt.bytes()? != serde_json::to_vec(&input.receipt)? {
        return Err(invalid(
            "composition differs from independently regenerated receipt and projections",
        ));
    }
    input.unchanged()?;
    rebuilt.source_receipt_sha256 = input.raw_hash();
    rebuilt.check_sources(&input.root)?;
    Ok(rebuilt)
}

/// Verify a composed root by rebuilding it from retained sources in private
/// scratch. Plain roots return None; any orphan composition/package marker fails.
/// Scratch defaults to the OS temp root/ecspect or ECSPECT_SCRATCH_ROOT. Input
/// directories need no write access. Sources remain trusted Nickel programs.
pub fn verify(source: &Path) -> Result<Option<Composition>, Error> {
    let Some(input) = Input::open(source)? else {
        return Ok(None);
    };
    let scratch = Stage::temporary(&[&input.root])?;
    let destination = scratch.root.join("regenerated");
    fs::create_dir(&destination)?;
    Ok(Some(rebuild(&input, &scratch.root, &destination)?))
}

/// Rebuild and publish a verified composition without the acquisition/base trees.
/// Output must not exist; no-replace publication currently requires Linux.
pub fn replay(source: &Path, output: &Path) -> Result<Composition, Error> {
    let input =
        Input::open(source)?.ok_or_else(|| invalid("replay requires a composed catalogue"))?;
    let destination = Stage::new(output, &[&input.root])?;
    let scratch = Stage::temporary(&[&input.root, destination.destination()?])?;
    let mut rebuilt = rebuild(&input, &scratch.root, &destination.root)?;
    // Replay emits the canonical receipt, even if the source was whitespace-edited.
    rebuilt.source_receipt_sha256 = rebuilt.fingerprint()?;
    destination.publish()?;
    Ok(rebuilt)
}
