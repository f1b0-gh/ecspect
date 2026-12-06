use ecspect_core::{
    Error,
    catalogue::Catalogue,
    consultation,
    documentation::NativeDocumentation,
    elastic::NativeMapping,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

const FIELD: &str = "ecspect.target.query.result";
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self, Error> {
        let parent = env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("explicit test root required".into()))?;
        let root = PathBuf::from(parent).join(format!(
            "identity-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("catalogue"))?;
        fs::write(
            root.join("catalogue/manifest.ncl"),
            r#"{
            format_version=1,ecs_version="9.5.0",entries=[
            {id="records/query",kind="record",module="record.ncl"},
            {id="objects/query",kind="extension_object",module="owner.ncl"}]}
        "#,
        )?;
        fs::write(
            root.join("catalogue/record.ncl"),
            r#"{record="query",
            schema={format_version=1,fields={"ecspect.target.query.result"={
            cardinality="scalar",allowed_values=["exists"]}}}}"#,
        )?;
        fs::write(
            root.join("catalogue/owner.ncl"),
            r#"{
            name="query_result_metadata",instantiated_as="query",roles=["target"],
            fields=[{path="ecspect.target.query.result",type="keyword",
            allowed_values=["exists","partial","not_found","error","unsupported"]}]}"#,
        )?;
        Ok(Self(root))
    }
    fn docs(&self) -> Result<NativeDocumentation, Error> {
        NativeDocumentation::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn canonical_hash(mut value: Value) -> Result<String, Error> {
    value.sort_all_objects();
    Ok(Sha256::digest(serde_json::to_vec(&value)?)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

#[test]
fn selection_mapping_identity_matches_the_default_canonical_record() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let plan = ValidationPlan::compile(
        &catalogue,
        &Selection::Record {
            definition: "records/query".into(),
        },
    )?;
    assert!(plan.composition().is_none());
    let sources = plan.sources().collect::<Vec<_>>();
    let index = sources
        .iter()
        .position(|source| source.id == "records/query")
        .ok_or_else(|| Error::Invalid("compiled record source absent".into()))?;
    let expected = canonical_hash(json!({"format_version":1,"sources":sources,
        "components":[{"source":index,"kind":"record","choice":"query"}],
        "composition":null}))?;
    let mapping = NativeMapping::from_selection(&plan)?;
    assert_eq!(
        mapping.index_body()["mappings"]["_meta"]["selection_source_sha256"],
        expected
    );
    Ok(())
}

#[test]
fn consultation_definition_identity_matches_the_evaluated_source() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let expected = canonical_hash(catalogue.definition("records/query")?)?;
    let result = consultation::field(&catalogue, &fixture.docs()?, "records/query", FIELD)?;
    assert_eq!(result["definition"]["evaluated_sha256"], expected);
    Ok(())
}

#[test]
fn consultation_owner_identity_matches_the_evaluated_source() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let expected = canonical_hash(catalogue.definition("objects/query")?)?;
    let result = consultation::field(&catalogue, &fixture.docs()?, "records/query", FIELD)?;
    assert_eq!(result["additive"]["owner"]["id"], "objects/query");
    assert_eq!(result["additive"]["owner"]["evaluated_sha256"], expected);
    Ok(())
}
