//! The admitted extension uses the same exact geographic domain as ECS.
use ecspect_core::{Error, raw_document::RawDocument, validation::SchemaCompiler};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn extension_geo_point_validates_exact_bounds_and_scalar_cardinality() -> Result<(), Error> {
    let object = serde_json::from_value(json!({
        "name":"telemetry_survey_area","instantiated_as":"survey_area","within":["telemetry"],"roles":["target"],
        "fields":[{"path":"event.ecspect.telemetry.survey_area.location","type":"geo_point"}]
    }))?;
    let parent = serde_json::from_value(
        json!({"name":"telemetry","instantiated_as":"telemetry","roles":["target"],
        "fields":[{"path":"event.ecspect.telemetry.sample_ref","type":"keyword"}]}),
    )?;
    let compiler = SchemaCompiler::new(BTreeMap::from([
        ("objects/area".into(), object),
        ("objects/telemetry".into(), parent),
    ]))?;
    let plan = compiler.compile(serde_json::from_value(
        json!({"format_version":1,"fields":{
            "event.ecspect.telemetry.survey_area.location":{"cardinality":"scalar","required":true}
        }}),
    )?)?;
    for (token, accepted) in [
        ("[180,90]", true),
        ("[2.000000000000000001,48]", true),
        (r#"{"lon":2,"lat":48}"#, true),
        (r#"{"type":"Point","coordinates":[2,48]}"#, true),
        ("[180.000000000000000001,0]", false),
        ("[0,-90.000000000000000001]", false),
        ("[[2,48]]", false),
        ("[2]", false),
        ("null", false),
        ("true", false),
        (r#"{"lon":"2","lat":48}"#, false),
    ] {
        let raw = format!(
            r#"{{"event":{{"ecspect":{{"telemetry":{{"survey_area":{{"location":{token}}}}}}}}}}}"#
        );
        assert_eq!(
            plan.validate(&RawDocument::parse(raw.as_bytes())?)
                .is_empty(),
            accepted,
            "{token}"
        );
    }
    Ok(())
}
