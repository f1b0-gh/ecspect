#![forbid(unsafe_code)]

use ecspect_core::{catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{collections::BTreeSet, error::Error, fs, path::PathBuf};

const PEERS: [(&str, &str, u64, usize); 4] = [
    (
        "ocsf.authentication.peer_endpoints",
        "authentication",
        3002,
        9,
    ),
    (
        "ocsf.authorize_session.peer_endpoints",
        "authorize_session",
        3003,
        5,
    ),
    (
        "ocsf.datastore_activity.peer_endpoints",
        "datastore_activity",
        6005,
        12,
    ),
    (
        "ocsf.event_log_actvity.peer_endpoints",
        "event_log_actvity",
        1008,
        12,
    ),
];
const SRC: &str = "/ecspect/target/endpoint_observation/0";
const DST: &str = "/ecspect/target/endpoint_observation/1";

#[test]
fn classified_peers_preserve_both_roles_in_each_activity() -> Result<(), Box<dyn Error>> {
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
            if matches!(activity, 0 | 99) {
                match class {
                    "authorize_session" => {
                        context["user"]["target"]["name"] =
                            json!("independently-qualified-subject");
                        context["entity"]["attributes"]["permissions"] = json!(["access"]);
                    }
                    "datastore_activity" => {
                        let independent = &cases[0]["context"];
                        context["entity"] = independent["entity"].clone();
                        context["ecspect"]["target"]["resource_context"] =
                            independent["ecspect"]["target"]["resource_context"].clone();
                        context["user"]["id"] = json!("independently-observed-actor");
                        context["event"]["ecspect"]["actor_observation"] = json!([
                            {"user":{"binding":"native_user","user_ref":"/user","uid_ref":"/user/id"}}
                        ]);
                        context["ecspect"]["target"]["event"]["actor_observation_ref"] =
                            json!("/event/ecspect/actor_observation/0");
                    }
                    "event_log_actvity" => context["entity"]["name"] = json!("independent-subject"),
                    _ => {}
                }
            }
            let ip = context["source"]["ip"].as_str().unwrap_or("192.0.2.20");
            let source = json!({
                "class_uid":uid,"activity_id":activity,
                "src_endpoint":{"ip":ip,"port":53000},
                "dst_endpoint":{"ip":ip,"hostname":"peer.example","port":1234}
            });
            let source_bytes = serde_json::to_vec(&source)?;
            let context_bytes = serde_json::to_vec(&context)?;
            let result = plan.project(&source_bytes, &context_bytes)?;
            let candidate = result.candidate.as_deref().ok_or_else(|| {
                format!(
                    "{class}/{activity}: {:?}; {:?}",
                    result.report.refusal, result.report.target_validation,
                )
            })?;
            let mut expected = context.clone();
            expected["source"]["ip"] = json!(ip);
            expected["source"]["port"] = json!(53000);
            expected["destination"] = json!({"ip":ip,"domain":"peer.example","port":1234});
            expected["ecspect"]["target"]["event"]["src_endpoint_ref"] = json!(SRC);
            expected["ecspect"]["target"]["event"]["dst_endpoint_ref"] = json!(DST);
            expected["ecspect"]["target"]["endpoint_observation"] = json!([
                    {"source_kind":"network_endpoint","native_scope":"source","native_ref":"/source",
                        "ip_ref":"/source/ip","port_ref":"/source/port"},
                    {"source_kind":"network_endpoint","native_scope":"destination","native_ref":"/destination",
                        "ip_ref":"/destination/ip","hostname_ref":"/destination/domain","port_ref":"/destination/port"}
            ]);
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
            if matches!(activity, 0 | 99) {
                let mut incomplete = context.clone();
                let missing = match class {
                    "authorize_session" => incomplete["entity"]
                        .as_object_mut()
                        .and_then(|fields| fields.remove("attributes")),
                    "datastore_activity" => incomplete["ecspect"]["target"]["event"]
                        .as_object_mut()
                        .and_then(|fields| fields.remove("actor_observation_ref")),
                    "event_log_actvity" => incomplete
                        .as_object_mut()
                        .and_then(|fields| fields.remove("entity")),
                    _ => None,
                };
                if missing.is_some() {
                    let bytes = serde_json::to_vec(&incomplete)?;
                    let refusal = plan.project(&source_bytes, &bytes)?;
                    assert!(refusal.candidate.is_none(), "{class}/{activity}");
                    assert_eq!(refusal.original, source_bytes);
                    assert_eq!(refusal.context, bytes);
                }
            }
            let mut wrong_route = context;
            if matches!(activity, 0 | 99) {
                wrong_route["event"]["ecspect"]["source_schema"]["classification"]["schema_class"] =
                    json!("dns_activity");
            } else {
                wrong_route["ecspect"]["activity"] = json!("not_a_supported_activity");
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
    assert_eq!(total, 38);
    Ok(())
}
