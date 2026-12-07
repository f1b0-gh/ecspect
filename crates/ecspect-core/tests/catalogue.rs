use ecspect_core::{Error, catalogue::Catalogue};
use serde_json::json;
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
                .ok_or_else(|| Error::Invalid("ECSPECT_TEST_RUN required".into()))?,
        );
        let p = root.join(format!(
            "catalogue-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p)?;
        fs::create_dir(p.join("catalogue"))?;
        fs::write(
            p.join("catalogue/object.ncl"),
            "{name=\"example\",field=\"source.ip\"}",
        )?;
        Ok(Self(p))
    }
    fn manifest(&self, entries: &str) -> Result<(), Error> {
        fs::write(
            self.0.join("catalogue/manifest.ncl"),
            format!("{{format_version=1,ecs_version=\"9.5.0\",entries=[{entries}]}}"),
        )?;
        Ok(())
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn loads_nickel_manifest_and_resolves_only_declared_ids() -> Result<(), Error> {
    let f = Fixture::new()?;
    f.manifest("{id=\"object/example\",kind=\"native_object\",module=\"object.ncl\"}")?;
    let c = Catalogue::load(&f.0)?;
    assert_eq!(c.len(), 1);
    assert!(!c.is_empty());
    assert_eq!(
        c.definition("object/example")?,
        json!({"name":"example","field":"source.ip"})
    );
    assert!(c.definition("../object.ncl").is_err());
    Ok(())
}
#[test]
fn refuses_duplicates_unknown_kinds_and_escaping_modules() -> Result<(), Error> {
    let f = Fixture::new()?;
    for entries in [
        "{id=\"x\",kind=\"native_object\",module=\"../escape.ncl\"}",
        "{id=\"x\",kind=\"invented\",module=\"object.ncl\"}",
        "{id=\"x\",kind=\"native_object\",module=\"object.ncl\"},{id=\"x\",kind=\"native_object\",module=\"object.ncl\"}",
        "{id=\"x\",kind=\"native_object\",module=\"missing.ncl\"}",
        "",
    ] {
        f.manifest(entries)?;
        assert!(Catalogue::load(&f.0).is_err(), "accepted {entries}");
    }
    Ok(())
}

#[test]
fn manifest_kinds_are_strings() -> Result<(), Box<dyn std::error::Error>> {
    use ecspect_core::catalogue::Kind;
    assert_eq!(
        serde_json::from_value::<Kind>(serde_json::json!("event"))?,
        Kind::Event
    );
    assert!(serde_json::from_value::<Kind>(serde_json::json!({"event":null})).is_err());
    Ok(())
}
