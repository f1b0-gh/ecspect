//! Real UAS classes: source area coordinates remain distinct from aircraft facts.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};

#[test]
#[ignore = "outside delivery scope: aviation and Unmanned Systems; retained historical source only"]
fn maintained_uas_geography_preserves_area_role_and_composes_with_count() -> Result<(), Error> {
    let root = env::var_os("ECSPECT_UAS_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let catalogue = Catalogue::load(&root)?;
    let aircraft: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/original-size-special/aircraft-context.json"),
    )?)?;
    let mut accepted = 0;
    let mut refused = 0;
    for (class, uid, native) in [
        ("drone_flights_activity", 8001, "drone_flight"),
        ("airborne_broadcast_activity", 8002, "airborne_broadcast"),
    ] {
        let plan = ConversionPlan::load(
            &catalogue,
            &format!("ocsf.{class}.operating_area_coordinates"),
        )?;
        let count =
            ConversionPlan::load(&catalogue, &format!("ocsf.{class}.operating_area_count"))?;
        for activity in [0, 1, 2, 99] {
            let context = if matches!(activity, 0 | 99) {
                json!({"@timestamp":"2026-11-25T12:00:00Z","event":{"dataset":"qualification.uas","action":"independent-observation"},
                    "ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id","reason":if activity==0 {"unknown_value"} else {"unsupported"}}]}}})
            } else {
                let mut value = aircraft.clone();
                value["ecspect"]["class"] = json!(native);
                value["ecspect"]["activity"] =
                    json!(if activity == 1 { "capture" } else { "record" });
                value
            };
            let bytes = serde_json::to_vec(&context)?;
            for (fields, output) in [
                (
                    json!({"coordinates":[2.0,48.0]}),
                    json!({"location":[2.0,48.0]}),
                ),
                (json!({"lat":48,"long":2}), json!({"location":[2,48]})),
                (json!({"lat":48}), json!({"latitude_decimal":"48"})),
                (json!({"long":2}), json!({"longitude_decimal":"2"})),
                (json!({}), json!({})),
            ] {
                let mut area = fields;
                area["city"] = json!("reported area");
                area["count"] = json!(3);
                let raw = serde_json::to_vec(
                    &json!({"class_uid":uid,"activity_id":activity,"unmanned_system_operating_area":area}),
                )?;
                let result = plan.project(&raw, &bytes)?;
                let candidate = result.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!("{class}/{activity}: {:?}", result.report))
                })?;
                let mut expected = context.clone();
                if output != json!({}) {
                    expected["event"]["ecspect"]["aviation"]["operating_area"] = output;
                }
                assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
                assert!(result.report.object_associations.is_empty());
                assert_eq!(result.original, raw);
                assert_eq!(result.context, bytes);
                assert!(!result.report.complete_source_conversion);
                assert!(
                    result
                        .report
                        .unconverted_source_attributes
                        .iter()
                        .any(|field| field == "unmanned_system_operating_area")
                );
                assert_eq!(
                    plan.project(&raw, candidate.as_bytes())?
                        .candidate
                        .as_deref(),
                    Some(candidate)
                );
                let counted = count
                    .project(&raw, &bytes)?
                    .candidate
                    .ok_or_else(|| Error::Invalid("count first refused".into()))?;
                let first = plan
                    .project(&raw, counted.as_bytes())?
                    .candidate
                    .ok_or_else(|| Error::Invalid("count then geography refused".into()))?;
                let second = count
                    .project(&raw, candidate.as_bytes())?
                    .candidate
                    .ok_or_else(|| Error::Invalid("geography then count refused".into()))?;
                assert_eq!(
                    serde_json::from_str::<Value>(&first)?,
                    serde_json::from_str::<Value>(&second)?
                );
                accepted += 1;
            }
            for area in [
                json!({"lat":48,"long":2}),
                json!({"city":" ","lat":48}),
                json!({"city":"r","lat":null}),
                json!({"city":"r","lat":91}),
                json!({"city":"r","coordinates":[2,48],"long":3}),
                json!([{"city":"r","lat":48,"long":2}]),
            ] {
                let raw = serde_json::to_vec(
                    &json!({"class_uid":uid,"activity_id":activity,"unmanned_system_operating_area":area}),
                )?;
                assert!(plan.project(&raw, &bytes)?.candidate.is_none());
                refused += 1;
            }
            let raw = serde_json::to_vec(
                &json!({"class_uid":uid,"activity_id":activity,"unmanned_system_operating_area":{"city":"r","lat":48,"long":2}}),
            )?;
            let mut conflict = context.clone();
            conflict["event"]["ecspect"]["aviation"]["operating_area"] = json!({"location":[3,48]});
            assert!(
                plan.project(&raw, &serde_json::to_vec(&conflict)?)?
                    .candidate
                    .is_none()
            );
            refused += 1;
            if !matches!(activity, 0 | 99) {
                let mut broken = context.clone();
                broken["event"]["ecspect"]["aviation"]["operator_ref"] = json!("/user");
                assert!(
                    plan.project(&raw, &serde_json::to_vec(&broken)?)?
                        .candidate
                        .is_none()
                );
                refused += 1;
            }
        }
    }
    assert_eq!(accepted, 40);
    assert_eq!(refused, 60);
    println!(
        "{}",
        json!({"classes":2,"activities":[0,1,2,99],"accepted":accepted,"refused":refused,"composition_orders":2,"complete_source_conversion":false})
    );
    Ok(())
}
