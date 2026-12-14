//! Actual pinned OCSF traversal; no object-count projection is claimed here.
use ecspect_core::{
    Error, catalogue::Catalogue, conversion::SourceObjectSelector, raw_document::RawDocument,
};
use std::{env, path::PathBuf};

fn root() -> Result<PathBuf, Error> {
    let root = env::var_os("ECSPECT_OBJECT_ROOT")
        .ok_or_else(|| Error::Invalid("explicit object-selector root required".into()))?;
    Ok(PathBuf::from(root).canonicalize()?)
}
#[test]
#[ignore = "explicit maintained OCSF root and exact source occurrence checks"]
fn pinned_observation_usages_preserve_occurrences_and_absent_counts() -> Result<(), Error> {
    let catalogue = Catalogue::load(&root()?)?;
    let raw = RawDocument::parse(include_bytes!("fixtures/object-count/raw.json"))?;
    let anomalies = SourceObjectSelector::compile(
        &catalogue,
        "detection_finding",
        &["anomaly_analyses", "anomalies", "observations"],
    )?;
    let baseline = SourceObjectSelector::compile(
        &catalogue,
        "detection_finding",
        &["anomaly_analyses", "baselines", "observations"],
    )?;
    assert_eq!(anomalies.class(), "detection_finding");
    assert_eq!(anomalies.object_type(), "observation");
    assert_eq!(
        anomalies.source_sha256(),
        "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee"
    );
    let selected = anomalies.select(&raw)?;
    assert_eq!(
        selected
            .occurrences
            .iter()
            .map(|v| v.pointer.as_str())
            .collect::<Vec<_>>(),
        [
            "/anomaly_analyses/0/anomalies/0/observations/0",
            "/anomaly_analyses/0/anomalies/0/observations/1",
            "/anomaly_analyses/0/anomalies/0/observations/2",
            "/anomaly_analyses/0/anomalies/1/observations/0",
            "/anomaly_analyses/1/anomalies/0/observations/0",
        ]
    );
    assert_eq!(
        selected
            .occurrences
            .iter()
            .map(|v| v.value.get("count").and_then(|n| n.number_token()))
            .collect::<Vec<_>>(),
        [
            Some("2"),
            Some("9007199254740993"),
            None,
            Some("0"),
            Some("11")
        ]
    );
    let selected = baseline.select(&raw)?;
    assert_eq!(selected.occurrences.len(), 1);
    assert_eq!(
        selected.occurrences[0].pointer,
        "/anomaly_analyses/0/baselines/0/observations/0"
    );
    assert_eq!(
        selected.occurrences[0]
            .value
            .get("count")
            .and_then(|n| n.number_token()),
        Some("7")
    );
    assert_eq!(
        selected.empty_collections,
        ["/anomaly_analyses/1/baselines"]
    );
    assert!(
        SourceObjectSelector::compile(
            &catalogue,
            "detection_finding",
            &["anomaly_analyses", "anomalies", "observations", "count"]
        )
        .is_err()
    );
    Ok(())
}
#[test]
#[ignore = "explicit maintained OCSF root and scalar UAS object checks"]
fn pinned_uas_usages_do_not_infer_array_or_aggregation_semantics() -> Result<(), Error> {
    let catalogue = Catalogue::load(&root()?)?;
    for (class, uid) in [
        ("airborne_broadcast_activity", 8002),
        ("drone_flights_activity", 8001),
    ] {
        let selector =
            SourceObjectSelector::compile(&catalogue, class, &["unmanned_system_operating_area"])?;
        assert_eq!(selector.object_type(), "unmanned_system_operating_area");
        let bytes =
            format!(r#"{{"class_uid":{uid},"unmanned_system_operating_area":{{"count":3}}}}"#);
        let raw = RawDocument::parse(bytes.as_bytes())?;
        let selected = selector.select(&raw)?;
        assert_eq!(selected.occurrences.len(), 1);
        assert_eq!(
            selected.occurrences[0].pointer,
            "/unmanned_system_operating_area"
        );
        assert_eq!(
            selected.occurrences[0]
                .value
                .get("count")
                .and_then(|n| n.number_token()),
            Some("3")
        );
        for bad in ["[]", "null", "3"] {
            let bytes = format!(r#"{{"class_uid":{uid},"unmanned_system_operating_area":{bad}}}"#);
            let raw = RawDocument::parse(bytes.as_bytes())?;
            assert!(selector.select(&raw).is_err());
        }
    }
    Ok(())
}
