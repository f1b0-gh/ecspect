use ecspect_core::{Error, crosswalk};
use serde_json::json;
use std::{env, fs, path::PathBuf};
#[test]
fn lookup_consumes_native_audit_rows() -> Result<(), Error> {
    let parent = PathBuf::from(
        env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("test run required".into()))?,
    );
    let path = parent.join(format!("lookup-{}.json", std::process::id()));
    fs::write(
        &path,
        serde_json::to_vec(
            &json!([{"id":0,"source":"class:sample.x","canonical":"classes.sample.attributes.x","target":"user.name"}]),
        )?,
    )?;
    let value = crosswalk::lookup(&path, "user.name")?;
    assert_eq!(value["rows"].as_array().map(Vec::len), Some(1));
    fs::remove_file(path)?;
    Ok(())
}
