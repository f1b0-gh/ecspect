#![forbid(unsafe_code)]

use ecspect_core::{
    catalogue::Catalogue,
    conversion::ConversionPlan,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, error::Error, fs, path::PathBuf};

const CLASSES: [(&str, u64, usize, bool); 2] = [
    ("data_security_finding", 2006, 6, true),
    ("web_resource_access_activity", 6004, 6, false),
];

fn fallback_context(class: &str, context: &mut Value, classified: &Value) {
    context["event"]["action"] = json!("provider_reported_action");
    context["event"]["ecspect"]["source_schema"]["classification"]["schema_class"] = json!(class);
    if class == "data_security_finding" {
        context["entity"] = classified["entity"].clone();
        context["event"]["ecspect"]["finding_context"] =
            classified["event"]["ecspect"]["finding_context"].clone();
    } else {
        context["http"] = json!({"request":{"method":"GET"}});
        context["ecspect"]["target"]["http"]["request_native_ref"] = json!("/http/request");
        context["entity"]["target"] = json!([
            {"name":"independent-original-resource",
             "ecspect":{"context":{"role":"web_resource"}}}
        ]);
        context["event"]["ecspect"]["web_resources"] = json!({
            "layout":"reported", "original_refs":["/entity/target/0"]
        });
    }
}

#[test]
fn finding_and_web_peers_respect_distinct_source_models() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixtures: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/whois/class-contexts.json"),
    )?)?;
    let groups = fixtures["groups"]
        .as_array()
        .ok_or("expected fixture groups")?;
    let catalogue = Catalogue::load(&root)?;
    let ids = CLASSES.map(|(class, _, _, _)| format!("ocsf.{class}.peer_endpoints"));
    let ids = ids.each_ref().map(String::as_str);
    let plans = ConversionPlan::load_many(&catalogue, &ids)?;
    assert_eq!(plans.len(), CLASSES.len());
    for (plan, (class, uid, count, destination)) in plans.iter().zip(CLASSES) {
        assert_eq!(plan.identity().id, format!("ocsf.{class}.peer_endpoints"));
        let cases = groups
            .iter()
            .find(|group| group["id"] == format!("ocsf.{class}.whois"))
            .and_then(|group| group["cases"].as_array())
            .ok_or("expected independent peer contexts")?;
        assert_eq!(cases.len(), count);
        let mut seen = BTreeSet::new();
        for case in cases {
            let activity = case["activity"].as_u64().ok_or("expected activity ID")?;
            assert!(seen.insert(activity));
            let mut context = case["context"].clone();
            if matches!(activity, 0 | 99) {
                fallback_context(class, &mut context, &cases[0]["context"]);
            }
            let ip = context["source"]["ip"].as_str().unwrap_or("192.0.2.21");
            let destination_ip = context["destination"]["ip"].as_str().unwrap_or(ip);
            let mut source = json!({"class_uid":uid,"activity_id":activity,
                "src_endpoint":{"ip":ip,"hostname":"client.example","port":51001}});
            if destination {
                source["dst_endpoint"] = json!({"ip":destination_ip,"port":443});
            }
            let raw = serde_json::to_vec(&source)?;
            let original = serde_json::to_vec(&context)?;
            let mut expected = context.clone();
            expected["source"]["ip"] = json!(ip);
            expected["source"]["domain"] = json!("client.example");
            expected["source"]["port"] = json!(51001);
            let pointer = "/ecspect/target/endpoint_observation/0";
            expected["ecspect"]["target"]["event"]["src_endpoint_ref"] = json!(pointer);
            expected["ecspect"]["target"]["endpoint_observation"] = json!([
                {"source_kind":"network_endpoint","native_scope":"source","native_ref":"/source",
                 "ip_ref":"/source/ip","hostname_ref":"/source/domain","port_ref":"/source/port"}
            ]);
            if destination {
                expected["destination"]["ip"] = json!(destination_ip);
                expected["destination"]["port"] = json!(443);
                expected["ecspect"]["target"]["event"]["dst_endpoint_ref"] =
                    json!("/ecspect/target/endpoint_observation/1");
                expected["ecspect"]["target"]["endpoint_observation"]
                    .as_array_mut()
                    .ok_or("expected peer observation list")?
                    .push(
                        json!({"source_kind":"network_endpoint","native_scope":"destination",
                                 "native_ref":"/destination","ip_ref":"/destination/ip",
                                 "port_ref":"/destination/port"}),
                    );
            }
            let result = plan.project(&raw, &original)?;
            let candidate = if let Some(candidate) = result.candidate.as_deref() {
                candidate
            } else {
                let diagnostic = if matches!(activity, 0 | 99) {
                    let plan = ValidationPlan::compile(
                        &catalogue,
                        &Selection::Record {
                            definition: if class == "data_security_finding" {
                                "records/data_security_finding_peer_source_roots".into()
                            } else {
                                format!("records/{class}_source_roots")
                            },
                        },
                    )?;
                    let bytes = serde_json::to_vec(&expected)?;
                    format!("{:?}", plan.validate_raw(&bytes)?.diagnostics)
                } else {
                    format!("{:?}", result.report.target_validation)
                };
                return Err(format!(
                    "{class}/{activity}: {:?}; {diagnostic}",
                    result.report.refusal
                )
                .into());
            };
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, raw);
            assert_eq!(result.context, original);
            assert_eq!(
                plan.project(&raw, candidate.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(candidate)
            );
            if class == "data_security_finding" {
                let mut wrong = context.clone();
                if matches!(activity, 0 | 99) {
                    wrong["event"]["ecspect"]["source_schema"]["classification"]["schema_class"] =
                        json!("detection_finding");
                } else {
                    wrong["entity"]["sub_type"] = json!("detection_finding");
                }
                let wrong = serde_json::to_vec(&wrong)?;
                let refusal = plan.project(&raw, &wrong)?;
                assert!(
                    refusal.candidate.is_none(),
                    "{class}/{activity} admitted wrong source family"
                );
                assert_eq!(refusal.original, raw);
                assert_eq!(refusal.context, wrong);
            }
            let mut rejected = context;
            rejected["source"] = json!({"ip":"192.0.2.99","domain":"other-owner.example"});
            let rejected = serde_json::to_vec(&rejected)?;
            let refusal = plan.project(&raw, &rejected)?;
            assert!(refusal.candidate.is_none(), "{class}/{activity}");
            assert_eq!(refusal.original, raw);
            assert_eq!(refusal.context, rejected);
        }
    }
    Ok(())
}
