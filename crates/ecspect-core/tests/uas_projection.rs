//! Maintained UAS owner counts with independent aircraft and unclassified contexts.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};

#[test]
#[ignore = "outside delivery scope: aviation and Unmanned Systems; retained historical source only"]
fn maintained_uas_counts_preserve_scoped_count_and_independent_context() -> Result<(), Error> {
    let root = PathBuf::from(
        env::var_os("ECSPECT_UAS_ROOT")
            .ok_or_else(|| Error::Invalid("explicit UAS root required".into()))?,
    );
    let catalogue = Catalogue::load(&root)?;
    let aircraft: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/original-size-special/aircraft-context.json"),
    )?)?;
    let mut accepted = 0;
    let mut refused = 0;
    let mut identities = Vec::new();
    for (source_class, uid, native_class) in [
        ("drone_flights_activity", 8001, "drone_flight"),
        ("airborne_broadcast_activity", 8002, "airborne_broadcast"),
    ] {
        let p = ConversionPlan::load(
            &catalogue,
            &format!("ocsf.{source_class}.operating_area_count"),
        )?;
        identities.push(serde_json::to_value(p.identity())?);
        for activity in [0, 1, 2, 99] {
            let mut context = if matches!(activity, 0 | 99) {
                json!({"@timestamp":"2026-11-20T12:00:00Z","event":{"dataset":"qualification.uas","action":"independent-observation"},
                    "ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id","reason":if activity==0 {"unknown_value"} else {"unsupported"}}]}}})
            } else {
                let mut v = aircraft.clone();
                v["ecspect"]["class"] = json!(native_class);
                v["ecspect"]["activity"] = json!(if activity == 1 { "capture" } else { "record" });
                v
            };
            let bytes = serde_json::to_vec(&context)?;
            let source_base = json!({"class_uid":uid,"activity_id":activity,"unmanned_system_operating_area":{"region":"independently reported operating area"}});
            for count in [None, Some(0_i64), Some(9007199254740993), Some(i64::MAX)] {
                let mut source = source_base.clone();
                let mut expected = context.clone();
                if let Some(count) = count {
                    source["unmanned_system_operating_area"]["count"] = json!(count);
                    expected["event"]["ecspect"]["aviation"]["operating_area"]["uas_count"] =
                        json!(count);
                }
                let raw = serde_json::to_vec(&source)?;
                let projection = p.project(&raw, &bytes)?;
                let candidate = projection.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!(
                        "{source_class}/{activity}: {:?}",
                        projection.report
                    ))
                })?;
                assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
                assert_eq!(projection.original, raw);
                assert_eq!(projection.context, bytes);
                assert_eq!(
                    projection.report.unconverted_source_attributes,
                    ["unmanned_system_operating_area"]
                );
                assert!(!projection.report.complete_source_conversion);
                assert!(projection.report.object_associations.is_empty());
                assert_eq!(
                    p.project(&raw, candidate.as_bytes())?.candidate.as_deref(),
                    Some(candidate)
                );
                accepted += 1;
            }
            for area in [
                json!({"count":1}),
                json!({"region":null,"count":1}),
                json!({"region":"r","count":-1}),
                json!({"region":"r","count":9223372036854775808_u64}),
                json!([{"region":"r","count":1}]),
            ] {
                let mut source = source_base.clone();
                source["unmanned_system_operating_area"] = area;
                let raw = serde_json::to_vec(&source)?;
                let r = p.project(&raw, &bytes)?;
                assert!(r.candidate.is_none());
                assert_eq!(serde_json::to_value(r.report.refusal)?, "source_value");
                refused += 1;
            }
            let mut source = source_base.clone();
            source["unmanned_system_operating_area"]["count"] = json!(3);
            let raw = serde_json::to_vec(&source)?;
            context["event"]["ecspect"]["aviation"]["operating_area"] = json!({"uas_count":4});
            assert!(
                p.project(&raw, &serde_json::to_vec(&context)?)?
                    .candidate
                    .is_none()
            );
            refused += 1;
            context["event"]["ecspect"]["aviation"]["operating_area"] = json!([]);
            assert!(
                p.project(&raw, &serde_json::to_vec(&context)?)?
                    .candidate
                    .is_none()
            );
            refused += 1;
            if !matches!(activity, 0 | 99) {
                let mut broken = serde_json::from_slice::<Value>(&bytes)?;
                broken["event"]["ecspect"]["aviation"]["operator_ref"] = json!("/user");
                let r = p.project(&raw, &serde_json::to_vec(&broken)?)?.candidate;
                assert!(r.is_none());
                refused += 1;
            }
        }
    }
    assert_eq!(accepted, 32);
    assert_eq!(refused, 60);
    println!(
        "{}",
        json!({"identities":identities,"activities":[0,1,2,99],"classes":2,"accepted":accepted,"refused":refused,"complete_source_conversion":false})
    );
    Ok(())
}
