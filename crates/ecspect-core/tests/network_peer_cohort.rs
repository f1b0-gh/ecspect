#![forbid(unsafe_code)]

use ecspect_core::{catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{collections::BTreeSet, error::Error, fs, path::PathBuf};

const PEERS: [(&str, &str, u64, usize); 3] = [
    (
        "ocsf.dhcp_activity.peer_endpoints",
        "dhcp_activity",
        4004,
        11,
    ),
    ("ocsf.rdp_activity.peer_endpoints", "rdp_activity", 4005, 10),
    ("ocsf.ssh_activity.peer_endpoints", "ssh_activity", 4007, 9),
];
const SRC: &str = "/ecspect/target/endpoint_observation/0";
const DST: &str = "/ecspect/target/endpoint_observation/1";

#[test]
fn network_peer_cohort_preserves_both_roles_in_each_activity() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let context_file = fs::read(root.join("fixtures/conversion/whois/class-contexts.json"))?;
    let fixtures: Value = serde_json::from_slice(&context_file)?;
    let groups = fixtures["groups"]
        .as_array()
        .ok_or("expected context groups")?;
    let catalogue = Catalogue::load(&root)?;
    let ids = PEERS.map(|(id, _, _, _)| id);
    let plans = ConversionPlan::load_many(&catalogue, &ids)?;
    assert_eq!(plans.len(), PEERS.len());
    let mut total = 0;
    for ((id, class, uid, expected_count), plan) in PEERS.into_iter().zip(&plans) {
        assert_eq!(plan.identity().id, id);
        assert_eq!(plan.source_descriptions().len(), 8);
        let donor = format!("ocsf.{class}.whois");
        let cases = groups
            .iter()
            .find(|group| group["id"] == donor)
            .and_then(|group| group["cases"].as_array())
            .ok_or("expected class contexts")?;
        assert_eq!(cases.len(), expected_count);
        let mut seen = BTreeSet::new();
        for case in cases {
            let activity = case["activity"].as_u64().ok_or("expected activity ID")?;
            assert!(seen.insert(activity));
            let mut context = case["context"].clone();
            context["event"]["sequence"] = json!(9007199254740993u64);
            if matches!(activity, 0 | 99) {
                context["event"]["action"] = json!("provider_reported_action");
                context["event"]["ecspect"]["source_schema"]["classification"]["schema_class"] =
                    json!(class);
            }
            let source = json!({
                "class_uid":uid,"activity_id":activity,
                "src_endpoint":{"ip":"192.0.2.20","port":53000},
                "dst_endpoint":{"ip":"192.0.2.20","hostname":"peer.example","port":1234}
            });
            let source_bytes = serde_json::to_vec(&source)?;
            let context_bytes = serde_json::to_vec(&context)?;
            let result = plan.project(&source_bytes, &context_bytes)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| format!("{class}/{activity}: {:?}", result.report.refusal))?;
            let mut expected = context.clone();
            expected["source"] = json!({"ip":"192.0.2.20","port":53000});
            expected["destination"] =
                json!({"ip":"192.0.2.20","domain":"peer.example","port":1234});
            expected["ecspect"]["target"] = json!({
                "event":{"src_endpoint_ref":SRC,"dst_endpoint_ref":DST},
                "endpoint_observation":[
                    {"source_kind":"network_endpoint","native_scope":"source","native_ref":"/source",
                        "ip_ref":"/source/ip","port_ref":"/source/port"},
                    {"source_kind":"network_endpoint","native_scope":"destination","native_ref":"/destination",
                        "ip_ref":"/destination/ip","hostname_ref":"/destination/domain","port_ref":"/destination/port"}
                ]
            });
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, source_bytes);
            assert_eq!(result.context, context_bytes);
            assert_eq!(
                plan.project(&source_bytes, candidate.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(candidate)
            );

            let mut swapped = expected.clone();
            swapped["ecspect"]["target"]["event"]["src_endpoint_ref"] = json!(DST);
            swapped["ecspect"]["target"]["event"]["dst_endpoint_ref"] = json!(SRC);
            let mut wrong_route = context;
            if matches!(activity, 0 | 99) {
                wrong_route["event"]["ecspect"]["source_schema"]["classification"]["schema_class"] =
                    json!("dns_activity");
            } else {
                wrong_route["network"]["protocol"] = json!("unexpected");
            }
            for rejected in [swapped, wrong_route] {
                let rejected = serde_json::to_vec(&rejected)?;
                let result = plan.project(&source_bytes, &rejected)?;
                assert!(result.candidate.is_none(), "{class}/{activity}");
                assert_eq!(result.original, source_bytes);
                assert_eq!(result.context, rejected);
            }
            total += 1;
        }
    }
    assert_eq!(total, 30);
    Ok(())
}
