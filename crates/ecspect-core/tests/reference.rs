use ecspect_core::{Error, ecs::EcsReference};
use std::{env, fs, path::PathBuf};
#[test]
fn compiled_reference_must_match_supplied_root() -> Result<(), Error> {
    let parent = PathBuf::from(
        env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("test run required".into()))?,
    );
    let root = parent.join(format!("reference-{}", std::process::id()));
    fs::create_dir(&root)?;
    fs::create_dir_all(root.join("reference/ecs"))?;
    fs::write(
        root.join("reference/ecs/9.5.0.ncl"),
        "{version=\"9.5.0\", fields={}}",
    )?;
    assert!(EcsReference::check_root(&root).is_err());
    fs::remove_dir_all(root)?;
    Ok(())
}
