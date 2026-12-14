#[path = "support/site_audit.rs"]
mod site_audit;

use ecspect_core::{Error, site_export, snapshot};
use serde_json::json;
use std::{env, fs, path::PathBuf};

fn fixture(label: &str) -> Result<PathBuf, Error> {
    let parent = PathBuf::from(
        env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("ECSPECT_TEST_RUN required".into()))?,
    );
    let root = parent.join(format!("site-source-{label}-{}", std::process::id()));
    fs::create_dir(&root)?;
    for name in [
        "catalogue",
        "reference",
        "reference/ocsf",
        "correspondences",
        "audit",
    ] {
        fs::create_dir(root.join(name))?;
    }
    fs::write(
        root.join("catalogue/manifest.ncl"),
        r#"{format_version=1,ecs_version="9.5.0",entries=[{id="objects/example",kind="native_object",module="object.ncl"}]}"#,
    )?;
    fs::write(
        root.join("catalogue/object.ncl"),
        r#"{name="example", large=9007199254740993, value=import "shared.ncl"}"#,
    )?;
    site_audit::install_sources(&root)?;
    fs::write(root.join("catalogue/shared.ncl"), "{meaning=42}\n")?;
    fs::write(
        root.join("correspondences/example.ncl"),
        "{source=\"example\"}\n",
    )?;
    let audit = root.join("audit");
    site_audit::write(
        &root,
        &audit,
        vec![
            json!({"id":0,"target":"user.name","target_type":"keyword","source":"class:user_query.user.name",
            "canonical":"objects.user.attributes.name","group_verified":true,"path_verified":true,
            "semantic_equivalence":"not_certified","nickel_definitions":["object.ncl"]}),
        ],
        json!([{"nickel_field":"user.name","type":"keyword","definitions":["object.ncl"],"mapping_rows":[0]}]),
    )?;
    Ok(root)
}

#[test]
fn encoded_source_paths_remain_importable_and_byte_exact() -> Result<(), Error> {
    let root = fixture("encoded")?;
    let name = "catalogue/é (x).ncl";
    let content = "{large=9007199254740993}\n";
    fs::write(root.join(name), content)?;
    fs::write(
        root.join("audit/inputs.json"),
        serde_json::to_vec(&snapshot::capture(&root)?)?,
    )?;
    let output = root.join("export");
    site_export::export(&root, &root.join("audit"), &output)?;
    assert_eq!(
        fs::read(output.join("knowledge/sources").join(name))?,
        content.as_bytes()
    );
    assert!(
        fs::read_to_string(output.join("knowledge/sources.md"))?
            .contains("sources/catalogue/%C3%A9%20%28x%29.ncl")
    );
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn hidden_sources_fail_before_a_complete_or_partial_site_is_created() -> Result<(), Error> {
    let root = fixture("hidden")?;
    fs::write(root.join("catalogue/.hidden.ncl"), "{hidden=true}")?;
    fs::write(
        root.join("audit/inputs.json"),
        serde_json::to_vec(&snapshot::capture(&root)?)?,
    )?;
    let output = root.join("export");
    let result = site_export::export(&root, &root.join("audit"), &output);
    assert!(
        matches!(result, Err(Error::Invalid(message)) if message.contains("cannot be published as an OKF asset"))
    );
    assert!(!output.exists());
    fs::remove_dir_all(root)?;
    Ok(())
}
