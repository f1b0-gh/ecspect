use ecspect_core::{
    catalogue::Catalogue,
    compilation::CompilationPhase,
    observables::{Registry, RegistryError},
    raw_document::RawDocument,
};
use std::{
    error::Error,
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self, Box<dyn Error>> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let parent = PathBuf::from(std::env::var_os("ECSPECT_TEST_RUN").ok_or("test run missing")?);
        fs::create_dir_all(&parent)?;
        let root = parent.join(format!(
            "observable-registry-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        let fixture = Self(root);
        for part in ["catalogue", "reference/ecs", "correspondences"] {
            fs::create_dir_all(fixture.0.join(part))?;
        }
        let core = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for name in [
            "ecs/9.5.0.ncl",
            "compatibility-policy.ncl",
            "field-policy.ncl",
            "lexical-policy.ncl",
        ] {
            fs::copy(
                core.join("reference").join(name),
                fixture.0.join("reference").join(name),
            )?;
        }
        fs::write(
            fixture.0.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[
          {id="observables",kind="observables",module="observables.ncl"},
          {id="events/identity/authentication",kind="event",module="event.ncl"}] }"#,
        )?;
        fs::write(
            fixture.0.join("catalogue/event.ncl"),
            r#"{class="authentication",domain="identity",
          compatible_event_category=["authentication"],activities=[{name="logon"}],
          schema={format_version=1,fields={"related.user"={cardinality="array"},"related.ip"={cardinality="array"}},
          record_references={seen={source="related.user",target={root="related.ip",value_type="string"}}}}}"#,
        )?;
        fs::write(
            fixture.0.join("catalogue/observables.ncl"),
            r#"{format_version=1,observables={
          pid={description=import "description.ncl",value_type="integer",fields=[{path="process.pid",owner="process"}]},
          selected={value_type="ip",fields=[{path="related.user",owner="related",selector={kind="reference",
          schema="events/identity/authentication",binding="seen",target="related.ip"}}]}}}"#,
        )?;
        fs::write(fixture.0.join("catalogue/description.ncl"), "\"first\"")?;
        Ok(fixture)
    }
    fn catalogue(&self) -> Result<Catalogue, ecspect_core::Error> {
        Catalogue::load(&self.0)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn report_keeps_compiled_sources_and_exact_values_without_later_io() -> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let registry = Registry::compile(&fixture.catalogue()?)?;
    assert_eq!(
        registry
            .sources()
            .iter()
            .map(|s| s.id.as_str())
            .collect::<Vec<_>>(),
        ["events/identity/authentication", "observables"]
    );
    fs::remove_dir_all(&fixture.0)?;
    let event = RawDocument::parse(br#"{"process":{"pid":9007199254740993},"related":{"user":["/related/ip/0"],"ip":["192.0.2.8"]}}"#)?;
    let report = registry.extract(&event, &[], Default::default())?;
    assert_eq!(report.extraction.occurrences.len(), 2);
    assert!(report.extraction.diagnostics.is_empty());
    let output = serde_json::to_string(&report)?;
    assert!(output.contains("9007199254740993"));
    assert!(output.contains("192.0.2.8"));
    assert_eq!(report.source_fingerprint, registry.fingerprint());
    assert_eq!(report.source_fingerprint.len(), 64);
    Ok(())
}

#[test]
fn imported_recipe_and_reference_changes_have_distinct_source_identities()
-> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let catalogue = fixture.catalogue()?;
    let a = Registry::compile(&catalogue)?;
    let same = Registry::compile(&catalogue)?;
    assert_eq!(a.fingerprint(), same.fingerprint());
    fs::write(fixture.0.join("catalogue/description.ncl"), "\"second\"")?;
    let b = Registry::compile(&catalogue)?;
    assert_ne!(a.fingerprint(), b.fingerprint());
    assert_eq!(
        a.sources()[0].evaluated_sha256,
        b.sources()[0].evaluated_sha256
    );
    assert_ne!(
        a.sources()[1].evaluated_sha256,
        b.sources()[1].evaluated_sha256
    );
    let path = fixture.0.join("catalogue/event.ncl");
    fs::write(
        &path,
        fs::read_to_string(&path)?
            .replace("name=\"logon\"", "name=\"logon\",description=\"changed\""),
    )?;
    let c = Registry::compile(&catalogue)?;
    assert_ne!(b.fingerprint(), c.fingerprint());
    assert_ne!(
        b.sources()[0].evaluated_sha256,
        c.sources()[0].evaluated_sha256
    );
    Ok(())
}

#[test]
fn source_drift_at_every_observed_phase_refuses_the_registry() -> Result<(), Box<dyn Error>> {
    for phase in [
        CompilationPhase::Inputs,
        CompilationPhase::Objects,
        CompilationPhase::Selections,
        CompilationPhase::SourceCheck,
    ] {
        let fixture = Fixture::new()?;
        let mut changed = false;
        let mut write_error = None;
        let result = Registry::compile_observed(&fixture.catalogue()?, &mut |progress| {
            if progress.phase == phase {
                changed = true;
                write_error = fs::write(fixture.0.join("correspondences/changed.ncl"), "{}").err();
            }
        });
        assert!(changed, "phase not reached: {phase:?}");
        assert!(write_error.is_none());
        assert!(
            matches!(result, Err(RegistryError::Source(ecspect_core::Error::Invalid(ref m))) if m.contains("sources changed"))
        );
    }
    Ok(())
}

#[test]
fn fresh_manifest_and_pinned_policies_cannot_be_bypassed() -> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let catalogue = fixture.catalogue()?;
    let manifest = fixture.0.join("catalogue/manifest.ncl");
    fs::write(
        &manifest,
        fs::read_to_string(&manifest)?.replace("kind=\"observables\"", "kind=\"record\""),
    )?;
    let error = Registry::compile(&catalogue)
        .err()
        .ok_or("stale manifest admitted")?;
    assert!(error.to_string().contains("kind"), "{error}");
    assert!(error.source().is_some());
    for policy in [
        "compatibility-policy.ncl",
        "field-policy.ncl",
        "lexical-policy.ncl",
    ] {
        let fixture = Fixture::new()?;
        fs::write(
            fixture.0.join("reference").join(policy),
            "{format_version=999}",
        )?;
        let error = Registry::compile(&fixture.catalogue()?)
            .err()
            .ok_or("modified policy admitted")?;
        assert!(error.to_string().contains("policy"), "{error}");
    }
    Ok(())
}

#[test]
fn recipe_findings_remain_structured() -> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let path = fixture.0.join("catalogue/observables.ncl");
    fs::write(
        &path,
        fs::read_to_string(&path)?.replace("process.pid", "made.up"),
    )?;
    let result = Registry::compile(&fixture.catalogue()?);
    assert!(matches!(result, Err(RegistryError::Recipes(ref findings)) if !findings.is_empty()));
    Ok(())
}

#[test]
fn object_authority_is_admitted_and_bound_even_without_a_selected_value()
-> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let manifest = fixture.0.join("catalogue/manifest.ncl");
    fs::write(&manifest, fs::read_to_string(&manifest)?.replace("entries=[", r#"entries=[{id="objects/extensions/demo",kind="extension_object",module="object.ncl"},"#))?;
    let object = fixture.0.join("catalogue/object.ncl");
    fs::write(
        &object,
        r#"{name="demo",instantiated_as="demo",roles=["target"],fields=[{path="dns.ecspect.demo.flag",type="boolean"}]}"#,
    )?;
    let catalogue = fixture.catalogue()?;
    let a = Registry::compile(&catalogue)?;
    assert!(
        a.sources()
            .iter()
            .any(|s| s.id == "objects/extensions/demo")
    );
    fs::write(
        &object,
        fs::read_to_string(&object)?.replace("boolean", "long"),
    )?;
    let b = Registry::compile(&catalogue)?;
    assert_ne!(a.fingerprint(), b.fingerprint());
    fs::write(
        &object,
        fs::read_to_string(&object)?.replace("dns.ecspect.demo.flag", "source.ip"),
    )?;
    assert!(
        Registry::compile(&catalogue).is_err(),
        "object cannot redefine native ECS"
    );
    Ok(())
}

#[test]
fn composition_appearance_cannot_be_hidden_outside_the_nickel_snapshot()
-> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let mut error = None;
    let result = Registry::compile_observed(&fixture.catalogue()?, &mut |p| {
        if p.phase == CompilationPhase::Inputs {
            error = fs::create_dir(fixture.0.join("composition")).err();
        }
    });
    assert!(error.is_none());
    assert!(
        matches!(result, Err(RegistryError::Source(ecspect_core::Error::Invalid(ref message))) if message.contains("composition"))
    );
    Ok(())
}
