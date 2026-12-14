//! Native admission must refuse bad extra ECS values before preparing any output.
use ecspect_core::{
    analytics::observations::{PreparationError, PreparationPlan, StorageLimits},
    elastic::NativeMapping,
    raw_document::RawDocument,
};
use serde_json::{Value, json};
use std::error::Error;

mod fixtures {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/native_observation_fixtures/records.rs"
    ));
}

#[test]
fn additional_ecs_domains_gate_elastic_and_observable_preparation() -> Result<(), Box<dyn Error>> {
    let p = fixtures::plans()?;
    // Both registries remain distinguishable; the fixture also proves that
    // the shared helper has not silently substituted a foreign authority.
    assert!(PreparationPlan::new(&p.dataset, &p.foreign, "raw", &["pid"]).is_err());
    let observations = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let mapping = NativeMapping::from_dataset(&p.dataset)?;
    let mut value: Value = serde_json::from_slice(fixtures::PID)?;
    let dns_control = RawDocument::parse(fixtures::DNS)?;
    assert!(p.dataset.validate("raw", &dns_control)?.structure_valid());
    value["network"] = json!({"bytes":42});
    let bytes = serde_json::to_vec(&value)?;
    let good = RawDocument::parse(&bytes)?;
    assert_eq!(
        observations
            .prepare(&fixtures::source()?, &good, StorageLimits::default())?
            .records()
            .len(),
        1
    );
    let prepared = mapping.prepare_dataset_create(&p.dataset, "raw", "logs-native", "id", &good)?;
    assert_eq!(prepared.receipt()["status"], "prepared");
    assert_eq!(prepared.assess(None)["status"], "unknown");
    for bad in [json!(1.5), Value::Null, json!("42")] {
        value["network"]["bytes"] = bad;
        let bytes = serde_json::to_vec(&value)?;
        let document = RawDocument::parse(&bytes)?;
        assert!(
            mapping
                .prepare_dataset_create(&p.dataset, "raw", "logs-native", "id", &document)
                .is_err(),
            "invalid extra ECS field produced an Elastic request"
        );
        assert!(
            matches!(
                observations.prepare(&fixtures::source()?, &document, StorageLimits::default()),
                Err(PreparationError::EventRefused(_))
            ),
            "invalid extra ECS field produced observable records"
        );
    }
    Ok(())
}
