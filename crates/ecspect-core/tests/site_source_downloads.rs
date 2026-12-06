#[path = "support/site_audit.rs"]
mod site_audit;
#[path = "support/site_refusals.rs"]
mod site_refusals;

use ecspect_core::{Error, site_export, snapshot};
use serde_json::json;
use std::{env, fs, path::PathBuf};

#[test]
fn source_downloads_preserve_exact_inputs_and_refuse_stale_audits() -> Result<(), Error> {
    let parent = PathBuf::from(
        env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("ECSPECT_TEST_RUN required".into()))?,
    );
    let root = parent.join(format!("site-source-export-{}", std::process::id()));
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
    let output = root.join("export");
    let receipt = site_export::export(&root, &audit, &output)?;
    assert_eq!(receipt["format_version"], 2);
    let snapshot = snapshot::capture(&root)?;
    assert_eq!(receipt["source_files"], snapshot.files.len());
    assert_eq!(receipt["source_bytes"], snapshot.bytes);
    for (name, hash) in &snapshot.files {
        let published = format!("sources/{name}");
        assert_eq!(receipt["files"][&published], *hash);
        assert_eq!(
            fs::read(root.join(name))?,
            fs::read(output.join("knowledge").join(&published))?
        );
    }
    let source = fs::read_to_string(output.join("knowledge/sources/catalogue/object.ncl"))?;
    assert!(source.contains("9007199254740993"));
    assert!(source.contains(r#"import "shared.ncl""#));
    assert!(
        output
            .join("knowledge/sources/catalogue/shared.ncl")
            .is_file()
    );
    let catalogue_page = fs::read_to_string(output.join("knowledge/catalogue.md"))?;
    assert!(catalogue_page.contains("](sources/catalogue/object.ncl)"));
    let sources_page = fs::read_to_string(output.join("knowledge/sources.md"))?;
    assert!(sources_page.contains("sources/catalogue/shared.ncl"));
    assert!(sources_page.contains("export-yaml"));
    assert!(sources_page.contains("export-json-schema"));
    assert_eq!(
        receipt,
        site_export::export(&root, &audit, &root.join("second-export"))?
    );
    let files = receipt["files"]
        .as_object()
        .ok_or_else(|| Error::Invalid("missing file inventory".into()))?;
    for name in files.keys() {
        assert_eq!(
            fs::read(output.join("knowledge").join(name))?,
            fs::read(root.join("second-export/knowledge").join(name))?
        );
    }
    let page = fs::read_to_string(output.join("knowledge/objects/user.md"))?;
    assert!(page.contains("type: reference"));
    assert!(!fs::read_to_string(output.join("knowledge/catalogue.md"))?.contains("../index.md"));
    assert!(page.contains("user.name"));
    assert!(page.contains("À établir"));
    assert!(page.contains("&lt;code&gt;"));
    assert!(!page.contains("<code>"));
    assert!(fs::read_to_string(output.join("knowledge/index.md"))?.contains("non certifiée"));
    assert!(site_export::export(&root, &audit, &output).is_err());
    site_refusals::check(&root, &audit)?;
    fs::write(root.join("catalogue/object.ncl"), r#"{name="changed"}"#)?;
    assert!(site_export::export(&root, &audit, &root.join("stale-export")).is_err());
    assert!(!root.join("stale-export").exists());
    if let Some(destination) = env::var_os("ECSPECT_SITE_SOURCE_FIXTURE") {
        fs::rename(output, destination)?;
    }
    fs::remove_dir_all(root)?;
    Ok(())
}
