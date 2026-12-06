//! Aviation is outside the delivered catalogue; shared security domains remain admitted.
use ecspect_core::{
    Error,
    catalogue::{Catalogue, Kind},
    compatibility::Compatibility,
    model,
    validation::SchemaCompiler,
};
use serde_json::json;
use std::{collections::BTreeMap, path::PathBuf};

#[test]
fn aviation_domain_is_rejected_without_rejecting_security_domains() -> Result<(), Error> {
    let checker = Compatibility::load()?;
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for domain in [
        "identity",
        "endpoint",
        "network",
        "messaging",
        "cloud",
        "data",
        "findings",
        "response",
        "aviation",
    ] {
        let event = json!({"class":"scope_probe","domain":domain,
            "compatible_event_category":["network"],"activities":[{"name":"observe"}]});
        let findings = checker.check_definition(
            "events/scope_probe",
            &model::decode(Kind::Event, event.clone())?,
        )?;
        let excluded = domain == "aviation";
        assert_eq!(
            findings.iter().any(|f| f.code == "D1"),
            excluded,
            "{domain}: {findings:?}"
        );
        assert_eq!(
            compiler
                .compile_event(serde_json::from_value(event)?)
                .is_err(),
            excluded,
            "{domain}"
        );
    }
    Ok(())
}

#[test]
fn active_catalogue_does_not_publish_aviation_definitions() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    for id in [
        "events/aviation/airborne_broadcast",
        "events/aviation/drone_flight",
        "objects/extensions/aviation",
        "objects/extensions/aviation_aircraft",
        "objects/extensions/aviation_operating_area",
    ] {
        assert!(
            catalogue.entry(id).is_none(),
            "excluded definition remains published: {id}"
        );
    }
    let unclassified = catalogue.definition("records/unclassified")?;
    assert!(!serde_json::to_string(&unclassified)?.contains("event.ecspect.aviation"));
    assert!(
        unclassified["schema"]["fields"]
            .as_object()
            .is_some_and(|fields| !fields.is_empty())
    );
    Ok(())
}
