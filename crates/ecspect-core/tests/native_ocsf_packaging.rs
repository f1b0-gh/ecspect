mod fixture {
    use ecspect_core::{Error, catalogue::Catalogue, dataset::DatasetPlan};
    use std::{
        env, fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };
    static NEXT: AtomicUsize = AtomicUsize::new(0);

    pub(crate) struct Fixture(pub(crate) PathBuf);
    impl Fixture {
        pub(crate) fn new() -> Result<Self, Error> {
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

    pub(crate) fn compiled(fixture: &Fixture) -> Result<DatasetPlan, Error> {
        DatasetPlan::compile(&Catalogue::load(&fixture.0)?, "release", "datasets/test")
    }
}

use ecspect_core::Error;
use fixture::{Fixture, compiled};
use std::fs;

const OLD_DIGEST: &str = "b124383abb10ae01eaceae29e3ef19b94a032283506302c5360397192bc011ed";
const NEW_DIGEST: &str = "66bfcbc7d92861b2c5614526317d73f389928747edbe420f4ff24bc43dc042ec";

#[test]
fn packaged_ocsf_reference_admits_the_canonical_release() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let path = fixture.0.join("catalogue/release.ncl");
    let original = fs::read_to_string(&path)?;
    assert_eq!(compiled(&fixture)?.release().ocsf_version(), "1.9.0");
    fs::write(
        &path,
        original
            .replace("1.9.0", "1.10.0")
            .replace(OLD_DIGEST, NEW_DIGEST),
    )?;
    assert_eq!(compiled(&fixture)?.release().ocsf_version(), "1.10.0");
    Ok(())
}

#[test]
fn packaged_ocsf_reference_still_refuses_foreign_release_pins() -> Result<(), Error> {
    let fixture = Fixture::new()?;
    let path = fixture.0.join("catalogue/release.ncl");
    let original = fs::read_to_string(&path)?;
    for altered in [
        original.replace(OLD_DIGEST, &"0".repeat(64)),
        original.replace(OLD_DIGEST, NEW_DIGEST),
        original.replace("1.9.0", "1.10.0"),
        original.replace("1.9.0", "2.0.0"),
    ] {
        assert_ne!(altered, original);
        fs::write(&path, altered)?;
        let refusal = compiled(&fixture)
            .err()
            .ok_or_else(|| Error::Invalid("foreign OCSF reference admitted".into()))?;
        assert!(
            refusal.to_string().contains("release ECS/OCSF pins differ"),
            "{refusal}"
        );
    }
    Ok(())
}
