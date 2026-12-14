#![forbid(unsafe_code)]

use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::PathBuf};

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}

#[test]
fn observation_endpoint_preserves_its_role_on_every_native_route() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let fixtures: Value =
        serde_json::from_slice(include_bytes!("fixtures/observation-endpoint-routes.json"))?;
    let families = fixtures["families"]
        .as_array()
        .ok_or_else(|| invalid("families required"))?;
    assert_eq!(families.len(), 11);
    let mut seen = BTreeSet::new();
    let mut passed = 0;
    for chunk in families.chunks(4) {
        let ids: Vec<_> = chunk
            .iter()
            .map(|family| {
                family["source"]["class"]
                    .as_str()
                    .map(|class| format!("ocsf.{class}.observation_point"))
                    .ok_or_else(|| invalid("source class required"))
            })
            .collect::<Result<_, _>>()?;
        let borrowed: Vec<_> = ids.iter().map(String::as_str).collect();
        let plans = ConversionPlan::load_many(&catalogue, &borrowed)?;
        for (plan, fixture) in plans.iter().zip(chunk) {
            let class = plan.identity().source.class.as_str();
            assert!(seen.insert(class.to_owned()));
            assert_eq!(
                serde_json::to_value(&plan.identity().source)?,
                fixture["source"]
            );
            let routes = fixture["routes"]
                .as_array()
                .ok_or_else(|| invalid("routes required"))?;
            let mut activities = BTreeSet::new();
            for route in routes {
                let activity = route["activity"]
                    .as_u64()
                    .ok_or_else(|| invalid("activity required"))?;
                assert!(activities.insert(activity));
                let mut context = route["context"].clone();
                context["event"]["sequence"] = json!(9007199254740993_u64);
                let native = serde_json::to_vec(&context)?;
                let header =
                    json!({"class_uid":plan.identity().source.class_uid,"activity_id":activity});
                let mut source = header.clone();
                source["observation_point_id"] = json!(3);
                source["observation_point"] = json!("Neither");
                source["network_observation_point"] = json!({
                    "ip":"192.0.2.15","hostname":"third-party-tap.example","port":443,
                    "uid_numeric":9007199254740993_u64
                });
                let raw = serde_json::to_vec(&source)?;
                let output = plan.project(&raw, &native)?;
                let candidate = output.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!("{class}/{activity}: {:?}", output.report))
                })?;
                let mut expected = context;
                expected["event"]["ecspect"]["network_observation"] = json!({
                    "point":"neither","point_label":"Neither",
                    "endpoint":{"ip":"192.0.2.15","hostname":"third-party-tap.example","port":443}
                });
                assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
                assert_eq!(output.original, raw);
                assert_eq!(output.context, native);
                assert_eq!(
                    plan.project(&raw, candidate.as_bytes())?
                        .candidate
                        .as_deref(),
                    Some(candidate)
                );
                let report = output
                    .report
                    .peer_records
                    .ok_or_else(|| invalid("projection report missing"))?;
                assert_eq!(report.pairs.len(), 4);
                assert_eq!(
                    report.unconverted,
                    ["/network_observation_point/uid_numeric"]
                );

                for (code, label) in [
                    (0, "Unknown"),
                    (1, "Source"),
                    (2, "Destination"),
                    (4, "Both"),
                    (99, "Provider-reported position"),
                ] {
                    let mut wrong = source.clone();
                    wrong["observation_point_id"] = json!(code);
                    wrong["observation_point"] = json!(label);
                    let raw = serde_json::to_vec(&wrong)?;
                    let refused = plan.project(&raw, &native)?;
                    assert!(refused.candidate.is_none(), "{class}/{activity}: {code}");
                    assert!(refused.report.peer_records.is_none());
                    assert_eq!(refused.original, raw);
                    assert_eq!(refused.context, native);
                }
                let mut absent = header;
                absent["observation_point_id"] = json!(3);
                let absent = serde_json::to_vec(&absent)?;
                let only_position = plan.project(&absent, &native)?;
                let only_position: Value = serde_json::from_str(
                    only_position
                        .candidate
                        .as_deref()
                        .ok_or_else(|| invalid("optional endpoint absence refused"))?,
                )?;
                assert_eq!(
                    only_position["event"]["ecspect"]["network_observation"],
                    json!({"point":"neither"})
                );
                assert!(
                    plan.project(&absent, candidate.as_bytes())?
                        .candidate
                        .is_none()
                );
                passed += 1;
            }
            println!("{class}: {} activity IDs passed", activities.len());
        }
    }
    assert_eq!(seen.len(), 11);
    assert_eq!(passed, 134);
    Ok(())
}
