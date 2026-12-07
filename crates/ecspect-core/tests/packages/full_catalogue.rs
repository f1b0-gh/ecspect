//! Explicit whole-corpus qualification; never included in ordinary fixture runs.
use super::{
    support::{ORIGINAL_RELEASE, PackageRelease},
    *,
};
use ecspect_core::{
    dataset::DatasetPlan,
    packages::{prepare, replay, verify},
    snapshot,
};
use std::{path::PathBuf, time::Instant};

#[test]
#[ignore = "whole-corpus composition/replay resource campaign"]
fn whole_catalogue_composition_replay_and_dataset() -> Result<(), Error> {
    replay_release(ORIGINAL_RELEASE, "1.10.0")
}

#[test]
#[ignore = "whole-corpus composition/replay resource campaign"]
fn whole_catalogue_ocsf_1_10_composition_replay_and_dataset() -> Result<(), Error> {
    replay_release(
        PackageRelease {
            entry: "release/ocsf_1_10_0",
            base: "V20261206",
            candidate: "V20261206.1",
            ocsf: "1.10.0",
        },
        ORIGINAL_RELEASE.ocsf,
    )
}

fn replay_release(release: PackageRelease, other_ocsf: &'static str) -> Result<(), Error> {
    let maintained = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let before = snapshot::capture(&maintained)?;
    let fixture = Fixture::new()?;
    // Copy only the exact maintained Nickel inputs, no target/site/history trees.
    fs::remove_dir_all(fixture.base())?;
    for area in ["catalogue", "reference", "correspondences"] {
        fs::create_dir_all(fixture.base().join(area))?;
    }
    for (name, digest) in &before.files {
        let bytes = fs::read(maintained.join(name))?;
        assert_eq!(hash(&bytes), *digest);
        let target = fixture.base().join(name);
        fs::create_dir_all(
            target
                .parent()
                .ok_or_else(|| Error::Invalid("parent missing".into()))?,
        )?;
        fs::write(target, bytes)?;
    }
    assert_eq!(snapshot::capture(&fixture.base())?, before);
    let path = fixture.base().join("catalogue/manifest.ncl");
    let original = fs::read_to_string(&path)?;
    let entries = r#"{"id"="datasets/package_qualification","kind"="dataset_config","module"="package-config.ncl"},{"id"="records/package_qualification","kind"="record","module"="package-record.ncl"},"#;
    let manifest = original.replacen("\"entries\"=[", &format!("\"entries\"=[{entries}"), 1);
    assert_ne!(manifest, original);
    fs::write(path, manifest)?;
    fs::write(
        fixture.base().join("catalogue/package-config.ncl"),
        format!(
            r#"{{format_version=1,dataset="qualification.packaged",catalogue_version="{}",ecs_version="9.5.0",roles_populated=["target"],selections=[{{kind="record",id="raw",name="package_qualification"}}]}}"#,
            release.candidate
        ),
    )?;
    fs::write(
        fixture.base().join("catalogue/package-record.ncl"),
        r#"{record="package_qualification",schema={format_version=1,fields={"dns.ecspect.demo.flag"={required=true,cardinality="scalar"}}}}"#,
    )?;
    let crossed = fixture.package_for(
        PackageRelease {
            ocsf: other_ocsf,
            ..release
        },
        "wrong",
        "",
        "",
    )?;
    let wrong_plan = fixture.plan_for(release, &[crossed])?;
    let wrong_output = fixture.0.join("wrong-candidate");
    let refusal = prepare(&fixture.base(), &wrong_plan, &wrong_output)
        .err()
        .ok_or_else(|| Error::Invalid("crossed OCSF package accepted".into()))?;
    assert!(refusal.to_string().contains("compatibility"), "{refusal}");
    assert!(!wrong_output.exists());

    let package = fixture.package_for(release, "demo", "", "")?;
    let acquisition = fixture.plan_for(release, &[package])?;
    let candidate = fixture.0.join("candidate");
    let start = Instant::now();
    let prepared = prepare(&fixture.base(), &acquisition, &candidate)?;
    let preparation_seconds = start.elapsed().as_secs_f64();
    fs::remove_dir_all(fixture.base())?;
    fs::remove_dir_all(fixture.0.join("acquisition"))?;
    let relocated = fixture.0.join("relocated");
    fs::rename(candidate, &relocated)?;
    let start = Instant::now();
    let verified =
        verify(&relocated)?.ok_or_else(|| Error::Invalid("missing composition".into()))?;
    let verification_seconds = start.elapsed().as_secs_f64();
    assert_eq!(prepared.fingerprint()?, verified.fingerprint()?);
    let start = Instant::now();
    let replayed = replay(&relocated, &fixture.0.join("replayed"))?;
    let replay_seconds = start.elapsed().as_secs_f64();
    assert_eq!(prepared.fingerprint()?, replayed.fingerprint()?);
    let start = Instant::now();
    let dataset = DatasetPlan::compile(
        &Catalogue::load(&relocated)?,
        release.entry,
        "datasets/package_qualification",
    )?;
    assert_eq!(dataset.release().ocsf_version(), release.ocsf);
    assert_eq!(dataset.release().version(), release.candidate);
    assert_eq!(prepared.release_id(), release.entry);
    let dataset_seconds = start.elapsed().as_secs_f64();
    fs::remove_dir_all(&relocated)?;
    assert!(dataset.validate_raw("raw", br#"{"event":{"dataset":"qualification.packaged"},"dns":{"ecspect":{"demo":{"flag":true}}}}"#)?.structure_valid());
    assert!(!dataset.validate_raw("raw", br#"{"event":{"dataset":"qualification.packaged"},"dns":{"ecspect":{"demo":{"flag":"wrong"}}}}"#)?.structure_valid());
    assert_eq!(snapshot::capture(&maintained)?, before);
    println!(
        "{}",
        serde_json::json!({
            "ocsf_version":release.ocsf, "package_release":release.entry, "crossed_pin_refused":refusal.to_string(),
            "maintained_nickel_files":before.files.len(), "maintained_nickel_bytes":before.bytes,
            "composition_fingerprint":prepared.fingerprint()?,
            "preparation_seconds":preparation_seconds,"verification_seconds":verification_seconds,
            "replay_seconds":replay_seconds,"dataset_seconds":dataset_seconds,
        "composed_payload_bytes":serde_json::to_value(prepared)?["outputs"]["bytes"],
            "acquisition_removed_before_replay":true,"event_validation_without_sources":true,
            "scope":"single shared-host observation; composition preparation, not event throughput"
        })
    );
    Ok(())
}
