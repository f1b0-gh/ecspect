//! Large shared definitions must remain readable on the normal test stack.
use ecspect_core::{Error, evaluate};
use std::{env, path::PathBuf};

#[test]
fn finding_identity_evaluates_on_the_default_stack() -> Result<(), Error> {
    let root = env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let class = evaluate(
        &root.join("catalogue/events/findings/finding/main.ncl"),
        Some("class"),
    )?;
    assert_eq!(class.as_str(), Some("finding"));
    Ok(())
}
