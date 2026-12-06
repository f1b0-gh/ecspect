#![forbid(unsafe_code)]

use ecspect_core::{
    catalogue::Catalogue,
    conversion::ConversionPlan,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, error::Error, fs, path::PathBuf};

const CLASSES: [(&str, u64, usize); 4] = [
    ("account_change", 3001, 14),
    ("entity_management", 3004, 15),
    ("group_management", 3006, 15),
    ("user_access", 3005, 6),
];

#[test]
fn source_peers_preserve_the_reported_role_through_each_activity() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixtures: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/whois/class-contexts.json"),
    )?)?;
    let groups = fixtures["groups"]
        .as_array()
        .ok_or("expected fixture groups")?;
    let catalogue = Catalogue::load(&root)?;
    let ids = CLASSES.map(|(class, _, _)| format!("ocsf.{class}.peer_endpoints"));
    let ids = ids.each_ref().map(String::as_str);
    let plans = ConversionPlan::load_many(&catalogue, &ids)?;
    assert_eq!(plans.len(), CLASSES.len());
    for (plan, (class, uid, count)) in plans.iter().zip(CLASSES) {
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
                context["event"]["action"] = json!("provider_reported_action");
                context["event"]["ecspect"]["source_schema"]["classification"]["schema_class"] =
                    json!(class);
                let classified = &cases[0]["context"];
                match class {
                    "account_change" => context["user"] = classified["user"].clone(),
                    "entity_management" => context["entity"] = classified["entity"].clone(),
                    "group_management" => {
                        let group_context = cases
                            .iter()
                            .find(|case| case["context"]["ecspect"]["class"] == "group_change")
                            .ok_or("expected independent group context")?;
                        context["group"] = group_context["context"]["group"].clone();
                    }
                    "user_access" => {
                        context["user"] = classified["user"].clone();
                        context["rule"] = classified["rule"].clone();
                    }
                    _ => {}
                }
            }
            let source = json!({"class_uid":uid,"activity_id":activity,
                "src_endpoint":{"ip":"192.0.2.21","hostname":"client.example","port":51001}});
            let raw = serde_json::to_vec(&source)?;
            let original = serde_json::to_vec(&context)?;
            let mut expected = context.clone();
            expected["source"] = json!({"ip":"192.0.2.21","domain":"client.example","port":51001});
            let pointer = "/ecspect/target/endpoint_observation/0";
            expected["ecspect"]["target"]["event"]["src_endpoint_ref"] = json!(pointer);
            expected["ecspect"]["target"]["endpoint_observation"] = json!([
                {"source_kind":"network_endpoint","native_scope":"source","native_ref":"/source",
                 "ip_ref":"/source/ip","hostname_ref":"/source/domain","port_ref":"/source/port"}
            ]);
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
