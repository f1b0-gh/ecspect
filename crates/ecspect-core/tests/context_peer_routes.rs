#![forbid(unsafe_code)]

use ecspect_core::{catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{collections::BTreeSet, error::Error, fs, path::PathBuf};

#[test]
fn ntp_and_tunnel_peers_preserve_independent_required_context() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixtures: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/whois/class-contexts.json"),
    )?)?;
    let groups = fixtures["groups"]
        .as_array()
        .ok_or("expected fixture groups")?;
    let catalogue = Catalogue::load(&root)?;
    let plans = ConversionPlan::load_many(
        &catalogue,
        &[
            "ocsf.ntp_activity.peer_endpoints",
            "ocsf.tunnel_activity.peer_endpoints",
        ],
    )?;
    assert_eq!(plans.len(), 2);
    for (plan, (class, uid, ids)) in plans.iter().zip([
        ("ntp_activity", 4013, &[0, 1, 2, 3, 4, 5, 6, 7, 99][..]),
        ("tunnel_activity", 4014, &[0, 1, 2, 3, 99][..]),
    ]) {
        assert_eq!(plan.identity().id, format!("ocsf.{class}.peer_endpoints"));
        let cases = groups
            .iter()
            .find(|group| group["id"] == format!("ocsf.{class}.whois"))
            .and_then(|group| group["cases"].as_array())
            .ok_or("expected protocol contexts")?;
        let mut seen = BTreeSet::new();
        for case in cases {
            let activity = case["activity"].as_u64().ok_or("expected activity ID")?;
            assert!(seen.insert(activity));
            let mut source = json!({"class_uid":uid,"activity_id":activity,
                "src_endpoint":{"ip":"192.0.2.20","port":51000},
                "dst_endpoint":{"ip":"192.0.2.20","port":123}});
            let mut context = case["context"].clone();
            let unclassified = matches!(activity, 0 | 99);
            if class == "ntp_activity" {
                source["version"] = json!("04");
            }
            if unclassified {
                context["event"]["action"] = json!("provider_action");
                context["event"]["ecspect"]["source_schema"]["classification"]["schema_class"] =
                    json!(class);
                if class == "ntp_activity" {
                    context["event"]["ecspect"]["ntp"] = json!({"version":"04"});
                } else {
                    context["ecspect"]["target"]["event"]["network_context"] = json!("tunnel");
                }
            }
            let raw = serde_json::to_vec(&source)?;
            let original = serde_json::to_vec(&context)?;
            let result = plan.project(&raw, &original)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| format!("{class}/{activity}: {:?}", result.report.refusal))?;
            let output: Value = serde_json::from_str(candidate)?;
            let mut wanted = context.clone();
            wanted["source"] = json!({"ip":"192.0.2.20","port":51000});
            wanted["destination"] = json!({"ip":"192.0.2.20","port":123});
            let root = "/ecspect/target/endpoint_observation";
            wanted["ecspect"]["target"]["event"]["src_endpoint_ref"] = json!(format!("{root}/0"));
            wanted["ecspect"]["target"]["event"]["dst_endpoint_ref"] = json!(format!("{root}/1"));
            wanted["ecspect"]["target"]["endpoint_observation"] = json!([
                {"source_kind":"network_endpoint","native_scope":"source","native_ref":"/source",
                    "ip_ref":"/source/ip","port_ref":"/source/port"},
                {"source_kind":"network_endpoint","native_scope":"destination","native_ref":"/destination",
                    "ip_ref":"/destination/ip","port_ref":"/destination/port"}
            ]);
            assert_eq!(output, wanted);
            assert_eq!(result.original, raw);
            assert_eq!(result.context, original);
            assert_eq!(
                plan.project(&raw, candidate.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(candidate)
            );
            if unclassified {
                if class == "ntp_activity" {
                    context["event"]["ecspect"]["ntp"]
                        .as_object_mut()
                        .ok_or("expected NTP context")?
                        .remove("version");
                } else {
                    context["ecspect"]["target"]["event"]
                        .as_object_mut()
                        .ok_or("expected tunnel context")?
                        .remove("network_context");
                }
                let rejected = serde_json::to_vec(&context)?;
                let refusal = plan.project(&raw, &rejected)?;
                assert!(refusal.candidate.is_none(), "missing {class} context");
                assert_eq!(refusal.original, raw);
                assert_eq!(refusal.context, rejected);
            }
        }
        assert_eq!(seen, ids.iter().copied().collect());
    }
    Ok(())
}
