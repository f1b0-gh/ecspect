use serde_json::Value;
use std::{env, fs, path::PathBuf, process::Command};

struct OwnerFixture(PathBuf);
impl Drop for OwnerFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn catalogue_field_cli_finds_a_separate_owner_and_refuses_competing_definitions()
-> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env::var_os("ECSPECT_TEST_RUN").ok_or("test run required")?)
        .join(format!("consultation-owner-cli-{}", std::process::id()));
    fs::create_dir(&root)?;
    let fixture = OwnerFixture(root);
    let root = &fixture.0;
    fs::create_dir(root.join("catalogue"))?;
    fs::create_dir_all(root.join("reference/ecs"))?;
    fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../reference/ecs/9.5.0-documentation.ncl"),
        root.join("reference/ecs/9.5.0-documentation.ncl"),
    )?;
    let manifest = r#"{format_version=1,ecs_version="9.5.0",entries=[
        {id="records/query",kind="record",module="record.ncl"},
        {id="objects/query",kind="extension_object",module="owner.ncl"}]}"#;
    fs::write(root.join("catalogue/manifest.ncl"), manifest)?;
    fs::write(
        root.join("catalogue/record.ncl"),
        r#"{record="query",schema={format_version=1,
        fields={"ecspect.target.query.result"={cardinality="scalar"}}}}"#,
    )?;
    let owner = r#"{name="query_metadata",instantiated_as="query",roles=["target"],
        fields=[{path="ecspect.target.query.result",type="keyword",allowed_values=["exists","not_found"]}]}"#;
    fs::write(root.join("catalogue/owner.ncl"), owner)?;
    let query = || {
        Command::new(env!("CARGO_BIN_EXE_ecspect"))
            .arg("catalogue-field")
            .arg(root)
            .args(["records/query", "ecspect.target.query.result"])
            .output()
    };
    let first = query()?;
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let value: Value = serde_json::from_slice(&first.stdout)?;
    assert!(value["native"].is_null());
    assert_eq!(value["additive"]["owner"]["id"], "objects/query");
    assert_eq!(
        value["additive"]["field"]["allowed_values"],
        serde_json::json!(["exists", "not_found"])
    );
    assert_eq!(value["qualification"]["semantic_mapping"], "not_evaluated");
    // Both positional representations decode through Serde but cannot support
    // the named JSON pointer and field contract exposed by this command.
    let mut invalid_successes = Vec::new();
    for positional in [
        r#"["query_metadata","query",[],["target"],false,{},{},
            [{path="ecspect.target.query.result",type="keyword",allowed_values=["exists"]}]]"#,
        r#"{name="query_metadata",instantiated_as="query",roles=["target"],
            fields=[["ecspect.target.query.result",false,"keyword",["exists"],false]]}"#,
    ] {
        fs::write(root.join("catalogue/owner.ncl"), positional)?;
        let rejected = query()?;
        if rejected.status.success() || !rejected.stdout.is_empty() {
            invalid_successes.push(positional);
        }
    }
    assert!(
        invalid_successes.is_empty(),
        "positional declarations admitted: {invalid_successes:?}"
    );
    fs::write(root.join("catalogue/owner.ncl"), owner)?;
    fs::write(
        root.join("catalogue/manifest.ncl"),
        manifest.replace(
            "}]}",
            r#"},{id="objects/competing",kind="extension_object",module="competing.ncl"}]}"#,
        ),
    )?;
    fs::write(
        root.join("catalogue/competing.ncl"),
        owner.replace("query_metadata", "competing_query_metadata"),
    )?;
    let rejected = query()?;
    assert!(!rejected.status.success());
    assert!(
        rejected.stdout.is_empty(),
        "no usable partial result on admission failure"
    );
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("ownership admission"));
    Ok(())
}

#[test]
fn catalogue_field_cli_reports_context_without_certifying_a_mapping()
-> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env::var_os("ECSPECT_TEST_RUN").ok_or("test run required")?)
        .join(format!("consultation-cli-{}", std::process::id()));
    fs::create_dir(&root)?;
    fs::create_dir(root.join("catalogue"))?;
    fs::create_dir_all(root.join("reference/ecs"))?;
    fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../reference/ecs/9.5.0-documentation.ncl"),
        root.join("reference/ecs/9.5.0-documentation.ncl"),
    )?;
    fs::write(
        root.join("catalogue/manifest.ncl"),
        r#"{format_version=1,ecs_version="9.5.0",entries=[{id="records/exit",kind="record",module="exit.ncl"}]}"#,
    )?;
    fs::write(
        root.join("catalogue/exit.ncl"),
        r#"{record="exit",schema={format_version=1,fields={"process.exit_code"={required=true}}}}"#,
    )?;
    let result = Command::new(env!("CARGO_BIN_EXE_ecspect"))
        .args(["catalogue-field"])
        .arg(&root)
        .args(["records/exit", "process.exit_code"])
        .output()?;
    fs::remove_dir_all(&root)?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let result: Value = serde_json::from_slice(&result.stdout)?;
    assert_eq!(result["declarations"][0]["rule"]["required"], true);
    assert_eq!(result["qualification"]["semantic_mapping"], "not_evaluated");
    assert_eq!(result["definition"]["id"], "records/exit");
    Ok(())
}
