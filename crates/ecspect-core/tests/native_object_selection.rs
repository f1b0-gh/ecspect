//! Maintained native owners used by the object-count conversion candidate.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::Value;
use std::{env, path::PathBuf};

#[test]
#[ignore = "explicit maintained root; selected finding owner layouts"]
fn maintained_anomaly_and_baseline_owners_preserve_occurrences() -> Result<(), Error> {
    let root = PathBuf::from(
        env::var_os("ECSPECT_OBJECT_ROOT")
            .ok_or_else(|| Error::Invalid("explicit object root required".into()))?,
    );
    let contract: Value =
        serde_json::from_slice(include_bytes!("fixtures/object-count/contract.json"))?;
    let selection: Selection = serde_json::from_value(contract["selection"].clone())?;
    let plan = ValidationPlan::compile(&Catalogue::load(&root)?, &selection)?;
    let anomaly = plan.object_selector("event.ecspect.anomaly_analysis.anomalies.observations")?;
    let baseline = plan.object_selector("event.ecspect.anomaly_analysis.baselines.observations")?;
    for bytes in [
        include_bytes!("fixtures/object-count/context.json").as_slice(),
        include_bytes!("fixtures/object-count/expected.json"),
    ] {
        let doc = RawDocument::parse(bytes)?;
        assert!(plan.validate(&doc).structure_valid());
        let selected = anomaly.select(&doc)?;
        assert_eq!(
            selected
                .occurrences
                .iter()
                .map(|o| o.pointer.as_str())
                .collect::<Vec<_>>(),
            [
                "/event/ecspect/anomaly_analysis/0/anomalies/0/observations/0",
                "/event/ecspect/anomaly_analysis/0/anomalies/0/observations/1",
                "/event/ecspect/anomaly_analysis/0/anomalies/0/observations/2",
                "/event/ecspect/anomaly_analysis/0/anomalies/1/observations/0",
                "/event/ecspect/anomaly_analysis/1/anomalies/0/observations/0",
            ]
        );
        assert_eq!(
            selected.occurrences[0].ancestors,
            [
                "/event/ecspect/anomaly_analysis/0",
                "/event/ecspect/anomaly_analysis/0/anomalies/0"
            ]
        );
        assert_eq!(
            selected.occurrences[4].ancestors,
            [
                "/event/ecspect/anomaly_analysis/1",
                "/event/ecspect/anomaly_analysis/1/anomalies/0"
            ]
        );
        let selected = baseline.select(&doc)?;
        assert_eq!(selected.occurrences.len(), 1);
        assert_eq!(
            selected.occurrences[0].pointer,
            "/event/ecspect/anomaly_analysis/0/baselines/0/observations/0"
        );
        assert_eq!(
            selected.empty_collections,
            ["/event/ecspect/anomaly_analysis/1/baselines"]
        );
    }
    let expected = RawDocument::parse(include_bytes!("fixtures/object-count/expected.json"))?;
    assert_eq!(
        anomaly.select(&expected)?.occurrences[1]
            .value
            .get("observation_count")
            .and_then(|v| v.number_token()),
        Some("9007199254740993")
    );
    assert!(
        plan.object_selector(
            "event.ecspect.anomaly_analysis.anomalies.observations.observation_count"
        )
        .is_err()
    );
    assert!(plan.object_selector("event.ecspect.unproven").is_err());
    let mut bad: Value =
        serde_json::from_slice(include_bytes!("fixtures/object-count/context.json"))?;
    bad["event"]["ecspect"]["anomaly_analysis"][1]["anomalies"][0]["observations"] = Value::Null;
    let bytes = serde_json::to_vec(&bad)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(anomaly.select(&doc).is_err());
    assert!(!plan.validate(&doc).structure_valid());
    Ok(())
}
