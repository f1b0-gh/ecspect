use super::*;

const NEW_PIN: &str = "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697";
const NEW_SOURCE: &str = "reference/ocsf/1.10.0.ncl";

fn new_spec(f: &Fixture, index: usize) -> Value {
    let mut spec = f.spec(index);
    spec["source"]["version"] = json!("1.10.0");
    spec["source"]["nickel_sha256"] = json!(NEW_PIN);
    spec
}

fn dual_fixture() -> Result<Fixture, Error> {
    let f = Fixture::new()?;
    fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(NEW_SOURCE),
        f.0.join(NEW_SOURCE),
    )?;
    Ok(f)
}

#[test]
fn standalone_release_selects_exact_source_and_checks_reported_version() -> Result<(), Error> {
    let f = dual_fixture()?;
    let catalogue = f.catalogue()?;
    let plan = ConversionPlan::compile(&catalogue, nickel(&new_spec(&f, 0))?.as_bytes())?;
    assert_eq!(plan.identity().source.nickel_sha256, NEW_PIN);
    let context = br#"{"event":{"action":"explicit"}}"#;
    for version in ["1.10.0", "1.9.0", "1.11.0", ""] {
        let input = serde_json::to_vec(
            &json!({"class_uid":0,"activity_id":99,"raw_data_size":7,"metadata":{"version":version}}),
        )?;
        let result = plan.project(&input, context)?;
        if version == "1.10.0" {
            let bytes = result
                .candidate
                .ok_or_else(|| invalid("valid release input refused"))?;
            assert_eq!(
                serde_json::from_str::<Value>(&bytes)?["event"]["ecspect"]["original"]["size_a"],
                7
            );
        } else {
            assert!(matches!(result.report.refusal, Some(Refusal::SourceHeader)));
            assert!(result.candidate.is_none());
        }
    }
    Ok(())
}

#[test]
fn registry_release_is_explicit_and_never_partially_admits_a_mixed_batch() -> Result<(), Error> {
    let f = dual_fixture()?;
    let release = OcsfRelease::V1_10_0;
    let directory = f.0.join(release.registry_directory());
    fs::create_dir(&directory)?;
    fs::copy(
        f.0.join("correspondences/native/manifest.ncl"),
        directory.join("manifest.ncl"),
    )?;
    let set = |index, spec: &Value| -> Result<(), Error> {
        fs::write(
            directory.join(format!("binding_{index}.ncl")),
            nickel(spec)?,
        )?;
        Ok(())
    };
    let wrapper = format!(
        r#"let old = import "../binding_0.ncl" in old & {{ source | force = old.source & {{ version | force = "1.10.0", nickel_sha256 | force = "{NEW_PIN}" }} }}"#
    );
    fs::write(directory.join("binding_0.ncl"), &wrapper)?;
    set(1, &new_spec(&f, 1))?;
    let cat = f.catalogue()?;
    let ids = ["binding.0", "binding.1"];
    let earlier = ConversionPlan::load(&cat, ids[0])?;
    let selected = ConversionPlan::load_many_for_release(&cat, &ids, release)?;
    assert_eq!(earlier.identity().source.nickel_sha256, SOURCE_SHA);
    assert_eq!(selected.len(), ids.len());
    assert_eq!(selected[0].identity().rule_sha256, hash(wrapper.as_bytes()));
    for (plan, id) in selected.iter().zip(ids) {
        assert_eq!(plan.identity().id, id);
        assert_eq!(plan.identity().source.nickel_sha256, NEW_PIN);
    }
    let selector =
        SourceObjectSelector::compile_for_release(&cat, "base_event", &["metadata"], release)?;
    assert_eq!(selector.source_sha256(), NEW_PIN);
    for metadata in [
        json!({"version":"1.9.0"}),
        json!({"version":null}),
        json!(false),
    ] {
        let bytes = serde_json::to_vec(&json!({"class_uid":0,"metadata":metadata}))?;
        let source = RawDocument::parse(&bytes)?;
        assert!(selector.select(&source).is_err());
    }
    let bytes = br#"{"class_uid":0,"metadata":{"version":"1.10.0"}}"#;
    assert_eq!(
        selector
            .select(&RawDocument::parse(bytes)?)?
            .occurrences
            .len(),
        1
    );
    let mut wrong_pin = new_spec(&f, 1);
    wrong_pin["source"]["nickel_sha256"] = json!(SOURCE_SHA);
    set(1, &wrong_pin)?;
    assert!(ConversionPlan::load_many_for_release(&cat, &ids, release).is_err());
    set(1, &f.spec(1))?;
    assert!(ConversionPlan::load_many_for_release(&cat, &ids, release).is_err());
    fs::copy(f.0.join("reference/ocsf/1.9.0.ncl"), f.0.join(NEW_SOURCE))?;
    assert!(ConversionPlan::load_for_release(&cat, ids[0], release).is_err());
    assert!(
        SourceObjectSelector::compile_for_release(&cat, "base_event", &["metadata"], release)
            .is_err()
    );
    assert!(OcsfRelease::parse("1.10").is_err());
    assert!(OcsfRelease::parse("1.11.0").is_err());
    Ok(())
}
