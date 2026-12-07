use ecspect_core::{Error, catalogue::Kind, compatibility::Compatibility, model};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn geographic_extension_type_preserves_native_types_and_owned_paths() -> Result<(), Error> {
    let checker = Compatibility::load()?;
    let types = BTreeMap::from([(
        "event.ecspect.telemetry.survey_area.location".into(),
        "geo_point".into(),
    )]);
    assert!(
        checker.check_types(&types).is_empty(),
        "{:?}",
        checker.check_types(&types)
    );
    let object = json!({"name":"telemetry_survey_area","instantiated_as":"survey_area","within":["telemetry"],"roles":["target"],
        "fields":[{"path":"event.ecspect.telemetry.survey_area.location","type":"geo_point"}]});
    let findings = checker.check_definition(
        "objects/extensions/telemetry_survey_area",
        &model::decode(Kind::ExtensionObject, object.clone())?,
    )?;
    assert!(findings.is_empty(), "{findings:?}");
    for (path, kind, code) in [
        ("source.ip", "geo_point", "I2"),
        ("source.geo.location", "keyword", "I2"),
        ("vendor.location", "geo_point", "I1"),
        (
            "event.ecspect.telemetry.survey_area.location",
            "geo_shape",
            "T1",
        ),
    ] {
        let findings = checker.check_types(&BTreeMap::from([(path.into(), kind.into())]));
        assert!(
            findings.iter().any(|f| f.code == code),
            "{path}: {findings:?}"
        );
    }
    // Ownership depends on the complete collection, not the local definition checker.
    let parent = serde_json::from_value(
        json!({"name":"telemetry","instantiated_as":"telemetry","roles":["target"],
        "fields":[{"path":"event.ecspect.telemetry.sample_ref","type":"keyword"}]}),
    )?;
    let mut objects = BTreeMap::from([
        ("objects/telemetry".into(), parent),
        (
            "objects/area".into(),
            serde_json::from_value(object.clone())?,
        ),
    ]);
    assert!(
        checker.check_objects(&objects).is_empty(),
        "{:?}",
        checker.check_objects(&objects)
    );
    let mut wrong = object;
    wrong["fields"][0]["path"] = json!("event.ecspect.telemetry.survey_area.unowned.location");
    objects.insert("objects/area".into(), serde_json::from_value(wrong)?);
    let findings = checker.check_objects(&objects);
    assert!(findings.iter().any(|f| f.code == "I5"), "{findings:?}");
    Ok(())
}
