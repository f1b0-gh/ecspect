use ecspect_core::{
    Error, analytics::DatasetDescriptor, catalogue::Catalogue, dataset::DatasetPlan,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self, Error> {
        let root = PathBuf::from(
            env::var_os("ECSPECT_TEST_RUN")
                .ok_or_else(|| Error::Invalid("test root required".into()))?,
        )
        .join(format!(
            "native-analytics-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("catalogue"))?;
        fs::create_dir_all(root.join("reference/ecs"))?;
        fs::create_dir(root.join("correspondences"))?;
        let core = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        fs::copy(
            core.join("reference/ecs/9.5.0.ncl"),
            root.join("reference/ecs/9.5.0.ncl"),
        )?;
        fs::copy(
            core.join("reference/compatibility-policy.ncl"),
            root.join("reference/compatibility-policy.ncl"),
        )?;
        fs::write(
            root.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[{id="release",kind="release",module="release.ncl"},{id="datasets/test",kind="dataset_config",module="config.ncl"},{id="records/raw",kind="record",module="record.ncl"}]}"#,
        )?;
        // Release identity fixture retained from the existing SDK dataset tests.
        fs::write(
            root.join("catalogue/release.ncl"),
            r#"{format_version=2,version="V20261111",stage="candidate",predecessor="V20261031.1",ecs={version="9.5.0",sha256="bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4"},ocsf={version="1.9.0",sha256="b124383abb10ae01eaceae29e3ef19b94a032283506302c5360397192bc011ed"},alignment="in_progress",notes={summary="fixture",scope=["selected structure"],changes=["native plans"],compatibility={status="unassessed",detail="no semantic claim"},migration=[],exceptions=[{scope="OCSF",disposition="pending",reason="not qualified",impact="no equivalence claim"}]}}"#,
        )?;
        fs::write(
            root.join("catalogue/config.ncl"),
            r#"{format_version=1,dataset="test.raw",catalogue_version="V20261111",ecs_version="9.5.0",roles_populated=[],selections=[{kind="record",id="raw",name="raw"}]}"#,
        )?;
        fs::write(
            root.join("catalogue/record.ncl"),
            r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"},"process.pid"={required=true,cardinality="scalar",minimum=0}}}}"#,
        )?;
        Ok(Self(root))
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn compiled(fixture: &Fixture) -> Result<DatasetPlan, Error> {
    DatasetPlan::compile(&Catalogue::load(&fixture.0)?, "release", "datasets/test")
}
#[test]
fn descriptor_shares_native_shape_and_authority_after_source_removal() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    fs::write(
        fixture.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={
      "event.action"={required=true,cardinality="scalar",allowed_values=["a","b"]},
      "process.pid"={required=true,cardinality="scalar",minimum=0},
      "dns.answers"={cardinality="array",fields={name={cardinality="scalar"},data={cardinality="scalar"}}},
      "container.labels"={cardinality="scalar",dictionary_values="string"},
      "entity.raw.evidence"={raw_type="json",cardinality="scalar"}},
      variant={field="event.action",cases={a={fields={"process.name"={cardinality="scalar"}}},b={fields={"process.name"={cardinality="array"}}}}}}}"#,
    )?;
    let plan = compiled(&fixture)?;
    fs::remove_dir_all(fixture.0.join("catalogue"))?;
    let descriptor = DatasetDescriptor::from_dataset(&plan)?;
    let again = DatasetDescriptor::from_dataset(&plan)?;
    assert_eq!(descriptor.bytes(), again.bytes());
    assert_eq!(descriptor.fingerprint(), again.fingerprint());
    assert!(
        descriptor.bytes().len() < 8192,
        "small selected descriptor unexpectedly expanded"
    );
    eprintln!("selected_descriptor_bytes={}", descriptor.bytes().len());
    let value: Value = serde_json::from_slice(descriptor.bytes())?;
    assert_eq!(value["format"], "ecspect-native-dataset-descriptor-v1");
    assert_eq!(value["catalogue_sha256"], plan.catalogue_fingerprint());
    assert_eq!(value["dataset_source_sha256"], plan.source_fingerprint());
    assert_eq!(value["dataset"], "test.raw");
    assert_eq!(value["selection_ids"], json!(["raw"]));
    assert_eq!(
        value["fields"]["process.pid"],
        json!({"native_type":"long","cardinality":"scalar","boundary":"leaf","literal_parent":false,"representations":["native"]})
    );
    assert_eq!(
        value["fields"]["process.name"]["cardinality"],
        "scalar_or_array"
    );
    assert_eq!(value["fields"]["dns.answers"]["cardinality"], "array");
    assert_eq!(value["fields"]["dns.answers"]["boundary"], "structural");
    assert_eq!(
        value["fields"]["dns.answers.name"]["native_type"],
        "keyword"
    );
    assert_eq!(
        value["fields"]["container.labels"]["boundary"],
        "dictionary"
    );
    assert_eq!(
        value["fields"]["container.labels"]["representations"],
        json!(["dictionary"])
    );
    assert_eq!(value["fields"]["entity.raw.evidence"]["boundary"], "opaque");
    assert_eq!(
        value["fields"]["entity.raw.evidence"]["native_type"],
        "json"
    );
    assert_eq!(value["catalogue_advisories"], json!([]));
    assert!(value.get("profile").is_none() && value.get("json_schema").is_none());
    let expected: String = Sha256::digest(descriptor.bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(descriptor.fingerprint(), expected);
    descriptor.verify_blob(descriptor.fingerprint(), descriptor.bytes())?;
    Ok(())
}
#[test]
fn descriptor_refuses_untrusted_references_payloads_and_foreign_contracts() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let plan = compiled(&fixture)?;
    let descriptor = DatasetDescriptor::from_dataset(&plan)?;
    for reference in [
        "",
        "../descriptor",
        &"0".repeat(64),
        &descriptor.fingerprint().to_ascii_uppercase(),
    ] {
        assert!(
            descriptor
                .verify_blob(reference, descriptor.bytes())
                .is_err()
        );
    }
    let mut corrupt = descriptor.bytes().to_vec();
    corrupt.push(b' ');
    assert!(
        descriptor
            .verify_blob(descriptor.fingerprint(), &corrupt)
            .is_err()
    );
    assert!(
        descriptor
            .verify_blob(descriptor.fingerprint(), b"{}")
            .is_err()
    );
    assert!(
        descriptor
            .verify_blob(descriptor.fingerprint(), &vec![b' '; 8 * 1024 * 1024 + 1])
            .is_err()
    );
    fs::write(
        fixture.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"},"process.pid"={required=true,cardinality="scalar",minimum=1}}}}"#,
    )?;
    let changed = DatasetDescriptor::from_dataset(&compiled(&fixture)?)?;
    assert_ne!(changed.fingerprint(), descriptor.fingerprint());
    // Same physical shapes still require the current validation-contract identity.
    let first: Value = serde_json::from_slice(descriptor.bytes())?;
    let second: Value = serde_json::from_slice(changed.bytes())?;
    assert_eq!(first["fields"], second["fields"]);
    assert!(
        changed
            .verify_blob(descriptor.fingerprint(), descriptor.bytes())
            .is_err()
    );
    Ok(())
}
