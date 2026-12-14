use ecspect_sdk_core::{
    Error,
    analytics::DatasetDescriptor,
    catalogue::Catalogue,
    dataset::DatasetPlan,
    descriptor_store::{DescriptorRegistry, Publication},
};
use std::{
    env, fs,
    path::PathBuf,
    process::Command,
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
        let core = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ecspect-core");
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

fn registry(fixture: &Fixture) -> Result<(PathBuf, DescriptorRegistry), Error> {
    let root = fixture.0.join("registry");
    fs::create_dir(&root)?;
    let store = DescriptorRegistry::open(&root)?;
    Ok((root, store))
}
#[test]
fn descriptor_publication_is_shared_and_readable_after_process_restart() -> Result<(), Error> {
    if let Some(root) = env::var_os("ECSPECT_DESCRIPTOR_REOPEN") {
        let root = PathBuf::from(root);
        let plan = DatasetPlan::compile(&Catalogue::load(&root)?, "release", "datasets/test")?;
        let descriptor = DatasetDescriptor::from_dataset(&plan)?;
        let store = DescriptorRegistry::open(&root.join("registry"))?;
        assert_eq!(
            store.read(descriptor.fingerprint(), &descriptor)?,
            descriptor.bytes()
        );
        assert_eq!(store.publish(&descriptor)?, Publication::AlreadyPresent);
        return Ok(());
    }
    let fixture = Fixture::new()?;
    let descriptor = DatasetDescriptor::from_dataset(&compiled(&fixture)?)?;
    let (root, store) = registry(&fixture)?;
    assert_eq!(store.publish(&descriptor)?, Publication::Created);
    assert_eq!(store.publish(&descriptor)?, Publication::AlreadyPresent);
    assert_eq!(
        store.read(descriptor.fingerprint(), &descriptor)?,
        descriptor.bytes()
    );
    assert_eq!(fs::read_dir(&root)?.count(), 1);
    let output = Command::new(env::current_exe()?)
        .arg("--exact")
        .arg("descriptor_publication_is_shared_and_readable_after_process_restart")
        .arg("--nocapture")
        .env("ECSPECT_DESCRIPTOR_REOPEN", &fixture.0)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed"));
    Ok(())
}
#[test]
fn missing_foreign_corrupt_and_wrong_length_descriptors_are_refused() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let descriptor = DatasetDescriptor::from_dataset(&compiled(&fixture)?)?;
    let (root, store) = registry(&fixture)?;
    assert!(store.read(descriptor.fingerprint(), &descriptor).is_err());
    assert_eq!(store.publish(&descriptor)?, Publication::Created);
    for reference in [
        "",
        "../outside",
        &"0".repeat(64),
        &descriptor.fingerprint().to_uppercase(),
    ] {
        assert!(store.read(reference, &descriptor).is_err());
    }
    fs::write(
        fixture.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"event.action"={required=true,cardinality="scalar"},"process.pid"={required=true,cardinality="scalar",minimum=1}}}}"#,
    )?;
    let foreign = DatasetDescriptor::from_dataset(&compiled(&fixture)?)?;
    assert_ne!(descriptor.fingerprint(), foreign.fingerprint());
    assert!(store.read(descriptor.fingerprint(), &foreign).is_err());
    let path = root.join(format!("{}.json", descriptor.fingerprint()));
    let mut corrupt = descriptor.bytes().to_vec();
    corrupt[0] = b'!';
    for bytes in [
        corrupt,
        descriptor.bytes()[..descriptor.bytes().len() - 1].to_vec(),
        [descriptor.bytes(), b" "].concat(),
    ] {
        fs::write(&path, &bytes)?;
        assert!(store.read(descriptor.fingerprint(), &descriptor).is_err());
        assert!(store.publish(&descriptor).is_err());
        assert_eq!(
            fs::read(&path)?,
            bytes,
            "conflicting artifact must not be overwritten"
        );
        assert_eq!(
            fs::read_dir(&root)?.count(),
            1,
            "failed publication leaked a temporary file"
        );
    }
    Ok(())
}
#[test]
fn concurrent_publishers_install_one_complete_descriptor() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let descriptor = DatasetDescriptor::from_dataset(&compiled(&fixture)?)?;
    let (root, store) = registry(&fixture)?;
    let results = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| store.publish(&descriptor)))
            .collect();
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .map_err(|_| Error::Invalid("publisher thread panicked".into()))?
            })
            .collect::<Result<Vec<_>, Error>>()
    })?;
    assert_eq!(
        results
            .iter()
            .filter(|v| **v == Publication::Created)
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|v| **v == Publication::AlreadyPresent)
            .count(),
        7
    );
    assert_eq!(fs::read_dir(&root)?.count(), 1);
    assert_eq!(
        store.read(descriptor.fingerprint(), &descriptor)?,
        descriptor.bytes()
    );
    Ok(())
}
#[test]
fn invalid_registry_and_non_file_artifacts_are_refused_without_cleanup_of_other_entries()
-> Result<(), Error> {
    let fixture = Fixture::new()?;
    let descriptor = DatasetDescriptor::from_dataset(&compiled(&fixture)?)?;
    assert!(DescriptorRegistry::open(&fixture.0.join("missing")).is_err());
    let file = fixture.0.join("regular-file");
    fs::write(&file, b"unrelated")?;
    assert!(DescriptorRegistry::open(&file).is_err());
    let (root, store) = registry(&fixture)?;
    let artifact = root.join(format!("{}.json", descriptor.fingerprint()));
    fs::create_dir(&artifact)?;
    assert!(store.read(descriptor.fingerprint(), &descriptor).is_err());
    assert!(store.publish(&descriptor).is_err());
    assert!(artifact.is_dir());
    fs::remove_dir(&artifact)?;
    let orphan = root.join(".ecspect-descriptor-other.tmp");
    fs::write(&orphan, b"other writer")?;
    assert_eq!(store.publish(&descriptor)?, Publication::Created);
    assert_eq!(fs::read(&orphan)?, b"other writer");
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let alias = fixture.0.join("registry-link");
        symlink(&root, &alias)?;
        assert!(DescriptorRegistry::open(&alias).is_err());
        fs::remove_file(&artifact)?;
        symlink(&file, &artifact)?;
        assert!(store.read(descriptor.fingerprint(), &descriptor).is_err());
        assert!(store.publish(&descriptor).is_err());
        assert_eq!(fs::read(&file)?, b"unrelated");
    }
    Ok(())
}
