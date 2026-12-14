#![forbid(unsafe_code)]

use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::PathBuf};

#[test]
fn transfer_peers_keep_distinct_owners_on_all_source_activities() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let fixtures: Vec<Value> =
        serde_json::from_slice(include_bytes!("fixtures/transfer-peer-routes.json"))?;
    let plans = ConversionPlan::load_many(
        &catalogue,
        &[
            "ocsf.ftp_activity.peer_endpoints",
            "ocsf.network_file_activity.peer_endpoints",
        ],
    )?;
    assert_eq!(fixtures.len(), plans.len());
    let mut total = 0;
    for (fixture, plan) in fixtures.iter().zip(plans.iter()) {
        assert_eq!(
            fixture["source"],
            serde_json::to_value(&plan.identity().source)?
        );
        let cases = fixture["routes"]
            .as_array()
            .ok_or_else(|| Error::Invalid("missing routes".into()))?;
        let mut activities = BTreeSet::new();
        for case in cases {
            let class = &plan.identity().source.class;
            let activity = &case["activity"];
            assert!(
                activities.insert(
                    activity
                        .as_u64()
                        .ok_or_else(|| Error::Invalid("invalid activity".into()))?
                )
            );
            let context = case["context"].clone();
            let raw = json!({
                "class_uid":plan.identity().source.class_uid,
                "activity_id":activity,
                "src_endpoint":{"ip":"192.0.2.11","hostname":"client.example","port":49152},
                "dst_endpoint":{"ip":"192.0.2.11","hostname":"storage.example","port":21}
            });
            let original = serde_json::to_vec(&raw)?;
            let native = serde_json::to_vec(&context)?;
            let projection = plan.project(&original, &native)?;
            let converted = projection.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!("{class}/{activity}: {:?}", projection.report))
            })?;
            let mut expected = context;
            expected["source"] = json!({"ip":"192.0.2.11","domain":"client.example","port":49152});
            expected["destination"] =
                json!({"ip":"192.0.2.11","domain":"storage.example","port":21});
            expected["ecspect"]["target"] = json!({
                "event":{"src_endpoint_ref":"/ecspect/target/endpoint_observation/0",
                         "dst_endpoint_ref":"/ecspect/target/endpoint_observation/1"},
                "endpoint_observation":[
                    {"source_kind":"network_endpoint","native_scope":"source","native_ref":"/source",
                     "ip_ref":"/source/ip","hostname_ref":"/source/domain","port_ref":"/source/port"},
                    {"source_kind":"network_endpoint","native_scope":"destination","native_ref":"/destination",
                     "ip_ref":"/destination/ip","hostname_ref":"/destination/domain","port_ref":"/destination/port"}
                ]
            });
            assert_eq!(serde_json::from_str::<Value>(converted)?, expected);
            assert_eq!(projection.original, original);
            assert_eq!(projection.context, native);
            let retried = plan.project(&original, converted.as_bytes())?;
            assert_eq!(retried.candidate.as_deref(), Some(converted));
            expected["ecspect"]["target"]["event"]["src_endpoint_ref"] =
                json!("/ecspect/target/endpoint_observation/1");
            let conflicting = serde_json::to_vec(&expected)?;
            let rejected = plan.project(&original, &conflicting)?;
            assert!(rejected.candidate.is_none());
            assert!(rejected.report.peer_records.is_none());
            assert_eq!(rejected.context, conflicting);
            total += 1;
        }
        assert_eq!(activities.len(), cases.len());
        eprintln!(
            "{}: {} activity cases",
            plan.identity().source.class,
            cases.len()
        );
    }
    assert_eq!(total, 26);
    Ok(())
}
