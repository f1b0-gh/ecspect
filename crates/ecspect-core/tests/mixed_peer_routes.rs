#![forbid(unsafe_code)]

use ecspect_core::{
    catalogue::Catalogue,
    conversion::ConversionPlan,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, error::Error, fs, path::PathBuf};

const CLASSES: [(&str, u64, usize, bool); 4] = [
    ("email_activity", 4009, 7, true),
    ("http_activity", 4002, 42, true),
    ("role_management", 3008, 13, false),
    ("user_management", 3007, 21, false),
];

fn fallback_context(class: &str, context: &mut Value, classified: &Value) {
    context["event"]["action"] = json!("provider_reported_action");
    context["event"]["ecspect"]["source_schema"]["classification"]["schema_class"] = json!(class);
    match class {
        "email_activity" => {
            context["email"] = json!({"from":{"address":["sender@example.test"]}});
            context["ecspect"]["target"]["email_source"] = json!({
                "source_class":"message", "from_ref":"/email/from/address/0", "direction_unmapped_code":0
            });
        }
        "http_activity" => {
            context["http"] = json!({"request":{"method":"GET"}});
        }
        "role_management" => {
            context["entity"]["target"] = json!([{"name":"independently-observed-role"}]);
            context["event"]["ecspect"]["role_relationships"]["iam_role_ref"] =
                json!("/event/ecspect/iam_role_observation/0");
            context["event"]["ecspect"]["iam_role_observation"] = json!([
                {"context":"managed_role","parent_ref":"/event/ecspect/role_relationships",
                 "native":{"binding":"managed_target","native_ref":"/entity/target/0",
                           "name_ref":"/entity/target/0/name"}}
            ]);
        }
        "user_management" => context["user"] = classified["user"].clone(),
        _ => {}
    }
}

#[test]
fn mixed_peers_preserve_exact_roles_and_independent_context() -> Result<(), Box<dyn Error>> {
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
                            definition: format!("records/{class}_source_roots"),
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
