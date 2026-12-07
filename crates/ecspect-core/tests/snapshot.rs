use ecspect_core::{Error, snapshot};
use std::{env, fs, path::PathBuf};

#[test]
fn source_identity_changes_with_content_and_refuses_external_symlinks() -> Result<(), Error> {
    let parent = PathBuf::from(
        env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("ECSPECT_TEST_RUN required".into()))?,
    );
    let root = parent.join(format!("snapshot-{}", std::process::id()));
    fs::create_dir(&root)?;
    for folder in ["catalogue", "reference", "correspondences"] {
        fs::create_dir(root.join(folder))?;
    }
    let input = root.join("catalogue/one.ncl");
    fs::write(&input, "{answer=1}")?;
    let first = snapshot::capture(&root)?;
    assert_eq!(first.files.len(), 1);
    assert_eq!(first, snapshot::capture(&root)?);
    fs::write(&input, "{answer=2}")?;
    assert_ne!(first.sha256, snapshot::capture(&root)?.sha256);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&parent, root.join("reference/escape"))?;
        assert!(snapshot::capture(&root).is_err());
    }
    fs::remove_dir_all(root)?;
    Ok(())
}
