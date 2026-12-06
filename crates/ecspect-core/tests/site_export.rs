use ecspect_core::{Error, site_export, snapshot};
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
    fs::write(
        root.join("reference/ocsf/1.9.0.ncl"),
        r#"{classes={sample={caption="Sample",attributes={x={type="string_t",description="<script>bad()</script>"},y={type="long_t"}}}},objects={}}"#,
    )?;
    let audit = root.join("audit");
    let files = [
        (
            "inputs.json",
            serde_json::to_value(snapshot::capture(&root)?)?,
        ),
        (
            "summary.json",
            json!({"ocsf_version":"1.9.0","source_attributes":2,"linked_attributes":1,"unlinked_attributes":1,"excluded_attributes":0,"semantic_equivalence":"not_certified"}),
        ),
        (
            "source_inventory.json",
            json!([
            {"canonical":"classes.sample.attributes.x","type":"string_t","mapping_rows":[0],"status":"paths_verified"},
            {"canonical":"classes.sample.attributes.y","type":"long_t","mapping_rows":[],"status":"unlinked"}]),
        ),
        (
            "fields.json",
            json!([{"id":0,"target":"user.name","source":"class:sample.x","canonical":"classes.sample.attributes.x","group_verified":true,"path_verified":true,"semantic_equivalence":"not_certified","nickel_definitions":["object.ncl"]}]),
        ),
        (
            "nickel_inventory.json",
            json!([{"nickel_field":"user.name","type":"keyword","definitions":["object.ncl"],"mapping_rows":[0]}]),
        ),
    ];
    for (name, value) in files {
        fs::write(audit.join(name), serde_json::to_vec(&value)?)?;
    }
    let output = root.join("export");
    site_export::export(&root, &audit, &output)?;
    let page = fs::read_to_string(output.join("knowledge/classes/sample.md"))?;
    assert!(page.contains("type: reference"));
    assert!(!fs::read_to_string(output.join("knowledge/catalogue.md"))?.contains("../index.md"));
    assert!(page.contains("user.name"));
    assert!(page.contains("À établir"));
    assert!(page.contains("&lt;script&gt;"));
    assert!(!page.contains("<script>"));
    assert!(fs::read_to_string(output.join("knowledge/index.md"))?.contains("non certifiée"));
    assert!(site_export::export(&root, &audit, &output).is_err());
    for (name, value) in [
        ("nickel_inventory.json", json!([])),
        (
            "nickel_inventory.json",
            json!([{"nickel_field":"user.name","type":"keyword","definitions":["object.ncl"],"mapping_rows":[]}]),
        ),
        (
            "nickel_inventory.json",
            json!([{"nickel_field":"user.name","type":"keyword","definitions":["object.ncl"],"mapping_rows":[0,0]}]),
        ),
        (
            "summary.json",
            json!({"ocsf_version":"1.9.0","source_attributes":2,"linked_attributes":2,"unlinked_attributes":0,"excluded_attributes":0,"semantic_equivalence":"not_certified"}),
        ),
        (
            "source_inventory.json",
            json!([
            {"canonical":"classes.sample.attributes.x","type":"string_t","mapping_rows":[999],"status":"paths_verified"},
            {"canonical":"classes.sample.attributes.y","type":"long_t","mapping_rows":[],"status":"unlinked"}]),
        ),
        (
            "fields.json",
            json!([{"id":0,"target":"user.name","source":"class:sample.x","canonical":"classes.sample.attributes.x","group_verified":true,"path_verified":true,"semantic_equivalence":"not_certified","nickel_definitions":["missing.ncl"]}]),
        ),
    ] {
        let original = fs::read(audit.join(name))?;
        fs::write(audit.join(name), serde_json::to_vec(&value)?)?;
        let bad = root.join("bad-export");
        assert!(site_export::export(&root, &audit, &bad).is_err());
        assert!(!bad.exists());
        fs::write(audit.join(name), original)?;
    }
    fs::write(root.join("catalogue/object.ncl"), r#"{name="changed"}"#)?;
    assert!(site_export::export(&root, &audit, &root.join("stale-export")).is_err());
    assert!(!root.join("stale-export").exists());
    fs::remove_dir_all(root)?;
    Ok(())
}
