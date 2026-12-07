#[path = "support/site_audit.rs"]
mod site_audit;
#[path = "support/site_refusals.rs"]
mod site_refusals;

use ecspect_core::{Error, site_export};
use serde_json::json;
use std::{env, fs, path::PathBuf};

#[test]
fn exports_verified_and_missing_relations_and_refuses_stale_audit() -> Result<(), Error> {
    let parent = PathBuf::from(
        env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("ECSPECT_TEST_RUN required".into()))?,
    );
    let root = parent.join(format!("site-export-{}", std::process::id()));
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
    fs::write(root.join("catalogue/object.ncl"), r#"{name="example"}"#)?;
    site_audit::install_sources(&root)?;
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
    site_export::export(&root, &audit, &output)?;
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
    fs::remove_dir_all(root)?;
    Ok(())
}
