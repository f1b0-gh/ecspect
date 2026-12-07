use super::*;
use ecspect_core::packages::{prepare, replay, verify};
use serde_json::{Value, json};
use std::path::Path;

fn receipt(root: &Path) -> Result<Value, Error> {
    Ok(serde_json::from_slice(&fs::read(
        root.join("composition/receipt.json"),
    )?)?)
}
fn save(root: &Path, value: &Value) -> Result<(), Error> {
    fs::write(
        root.join("composition/receipt.json"),
        serde_json::to_vec_pretty(value)?,
    )?;
    Ok(())
}
fn rehash_outputs(root: &Path, value: &mut Value) -> Result<(), Error> {
    fn walk(
        root: &Path,
        dir: &Path,
        files: &mut serde_json::Map<String, Value>,
        dirs: &mut Vec<String>,
        bytes: &mut u64,
    ) -> Result<(), Error> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let name = path
                .strip_prefix(root)
                .map_err(|e| Error::Invalid(e.to_string()))?
                .to_str()
                .ok_or_else(|| Error::Invalid("non UTF-8 fixture path".into()))?
                .to_owned();
            if entry.file_type()?.is_dir() {
                dirs.push(name);
                walk(root, &path, files, dirs, bytes)?;
            } else if name != "composition/receipt.json" {
                let content = fs::read(path)?;
                *bytes += content.len() as u64;
                files.insert(name, json!(support::hash(&content)));
            }
        }
        Ok(())
    }
    let mut files = serde_json::Map::new();
    let mut dirs = Vec::new();
    let mut bytes = 0;
    walk(root, root, &mut files, &mut dirs, &mut bytes)?;
    dirs.sort();
    value["outputs"] = json!({"files":files,"directories":dirs,"bytes":bytes});
    Ok(())
}

#[test]
fn replay_is_independent_of_acquisition_base_and_location() -> Result<(), Error> {
    let f = Fixture::new()?;
    f.package("demo", "", "")?;
    let dir = f.0.join("acquisition/demo");
    let text = fs::read_to_string(dir.join("manifest.ncl"))?.replace(
        "files={",
        &format!(
            "files={{\"manifest.ncl\"={{sha256=\"{}\"}},",
            support::hash(b"true")
        ),
    );
    fs::rename(dir.join("manifest.ncl"), dir.join("request.ncl"))?;
    fs::write(dir.join("request.ncl"), &text)?;
    fs::write(dir.join("manifest.ncl"), b"true")?;
    let plan = f.plan(&[("demo/request.ncl".into(), support::hash(text.as_bytes()))])?;
    let candidate = f.0.join("candidate");
    let created = prepare(&f.base(), &plan, &candidate)?;
    fs::remove_dir_all(f.base())?;
    fs::remove_dir_all(f.0.join("acquisition"))?;
    let moved = f.0.join("moved");
    fs::rename(candidate, &moved)?;
    let checked =
        verify(&moved)?.ok_or_else(|| Error::Invalid("composition not recognized".into()))?;
    assert_eq!(created.fingerprint()?, checked.fingerprint()?);
    let again = f.0.join("again");
    let replayed = replay(&moved, &again)?;
    assert_eq!(replayed.fingerprint()?, checked.fingerprint()?);
    assert_eq!(receipt(&moved)?, receipt(&again)?);
    assert_eq!(
        fs::read(again.join("catalogue/packages/demo/sources/manifest.ncl"))?,
        b"true"
    );
    assert!(replay(&moved, &again).is_err());
    assert!(replay(&moved, &moved.join("inside")).is_err());
    Ok(())
}

#[test]
fn verification_distinguishes_plain_roots_from_missing_receipts() -> Result<(), Error> {
    let f = Fixture::new()?;
    assert!(verify(&f.base())?.is_none());
    fs::create_dir(f.base().join("composition"))?;
    assert!(verify(&f.base()).is_err());
    fs::remove_dir(f.base().join("composition"))?;
    fs::create_dir(f.base().join("catalogue/packages"))?;
    assert!(verify(&f.base()).is_err());
    Ok(())
}

#[test]
fn verification_refuses_changes_missing_files_and_unknown_json() -> Result<(), Error> {
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let output = f.0.join("candidate");
    prepare(&f.base(), &f.plan(&[package])?, &output)?;
    let path = output.join("catalogue/packages/demo/sources/sample.log");
    let original = fs::read(&path)?;
    fs::write(&path, b"different")?;
    assert!(verify(&output).is_err());
    fs::remove_file(&path)?;
    assert!(verify(&output).is_err());
    fs::write(&path, original)?;
    fs::create_dir(output.join("unexpected"))?;
    assert!(verify(&output).is_err());
    fs::remove_dir(output.join("unexpected"))?;
    let value = receipt(&output)?;
    let mut bad = value.clone();
    bad["base"]["ignored"] = json!(true);
    save(&output, &bad)?;
    assert!(verify(&output).is_err());
    let duplicate = serde_json::to_string(&value)?.replacen("{", "{\"format_version\":1,", 1);
    fs::write(output.join("composition/receipt.json"), duplicate)?;
    assert!(verify(&output).is_err());
    save(&output, &value)?;
    Ok(())
}

#[test]
fn verification_rederives_ownership_and_projections_despite_rehashed_receipt() -> Result<(), Error>
{
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let output = f.0.join("candidate");
    prepare(&f.base(), &f.plan(&[package])?, &output)?;
    let original = receipt(&output)?;
    let mut bad = original.clone();
    bad["ownership"]["fields"]["dns.ecspect.demo.flag"] = json!("intruder");
    save(&output, &bad)?;
    assert!(verify(&output).is_err());
    save(&output, &original)?;
    fs::write(output.join("catalogue/manifest.ncl"), "{}")?;
    let mut forged = original;
    rehash_outputs(&output, &mut forged)?;
    save(&output, &forged)?;
    assert!(verify(&output).is_err());
    let destination = f.0.join("replayed");
    assert!(replay(&output, &destination).is_err());
    assert!(!destination.exists());
    Ok(())
}

#[test]
fn verification_refuses_inventoried_extras_and_unsafe_inventory_paths() -> Result<(), Error> {
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let output = f.0.join("candidate");
    prepare(&f.base(), &f.plan(&[package])?, &output)?;
    let original = receipt(&output)?;
    fs::write(output.join("unexpected.txt"), b"rehashed but not derivable")?;
    let mut forged = original.clone();
    rehash_outputs(&output, &mut forged)?;
    save(&output, &forged)?;
    assert!(verify(&output).is_err());
    fs::remove_file(output.join("unexpected.txt"))?;
    for name in ["../outside", "/absolute", "catalogue/../outside"] {
        let mut bad = original.clone();
        bad["outputs"]["files"][name] = json!(hash(b"outside"));
        save(&output, &bad)?;
        assert!(verify(&output).is_err());
    }
    save(&output, &original)?;
    Ok(())
}

#[cfg(unix)]
#[test]
fn verification_refuses_symlink_roots_receipts_and_payloads() -> Result<(), Error> {
    use std::os::unix::fs::symlink;
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let output = f.0.join("candidate");
    prepare(&f.base(), &f.plan(&[package])?, &output)?;
    let alias = f.0.join("alias");
    symlink(&output, &alias)?;
    assert!(verify(&alias).is_err());
    for name in [
        "composition/receipt.json",
        "catalogue/packages/demo/sources/sample.log",
    ] {
        let path = output.join(name);
        let retained = f.0.join("original");
        fs::rename(&path, &retained)?;
        symlink(&retained, &path)?;
        assert!(verify(&output).is_err());
        fs::remove_file(&path)?;
        fs::rename(&retained, &path)?;
    }
    Ok(())
}
