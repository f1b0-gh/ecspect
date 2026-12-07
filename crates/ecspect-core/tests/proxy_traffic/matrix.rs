//! Remaining proxy classes: local plan ownership and independent context/value oracles.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::path::Path;

struct Plans {
    proxy: ConversionPlan,
    previous: Option<(ConversionPlan, ConversionPlan)>,
}
fn has_previous_converters(class: &str) -> bool {
    !matches!(
        class,
        "tunnel_activity" | "web_resources_activity" | "web_resource_access_activity"
    )
}
fn expected_count(class: &str) -> Result<usize, Error> {
    match class {
        "network_activity" | "ntp_activity" | "ssh_activity" => Ok(9),
        "dhcp_activity" => Ok(11),
        "dns_activity" | "tunnel_activity" => Ok(5),
        "ftp_activity" | "smb_activity" => Ok(8),
        "http_activity" => Ok(42),
        "network_file_activity" => Ok(18),
        "rdp_activity" | "web_resources_activity" => Ok(10),
        "web_resource_access_activity" => Ok(6),
        _ => Err(Error::Invalid("outside the thirteen proxy classes".into())),
    }
}
fn cases(class: &str) -> Result<Vec<Value>, Error> {
    let mut all: Vec<Value> = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/network_traffic/network-traffic-native-routes/fixture/cases.json"
    )))?;
    assert_eq!(all.len(), 9);
    for case in &mut all {
        case["source_class"] = json!("network_activity");
    }
    let previous: Vec<Value> = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/network_traffic/network-traffic-propagation/cases.json"
    )))?;
    assert_eq!(previous.len(), 120);
    all.extend(previous);
    let new: Vec<Value> = serde_json::from_str(include_str!("extra-contexts.json"))?;
    assert_eq!(new.len(), 21);
    all.extend(new);
    assert_eq!(all.len(), 150);
    let selected: Vec<_> = all
        .into_iter()
        .filter(|c| c["source_class"] == class)
        .collect();
    assert_eq!(selected.len(), expected_count(class)?);
    Ok(selected)
}
fn prepare(class: &str) -> Result<Plans, Error> {
    let catalogue = Catalogue::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    eprintln!("preparing registered proxy {class}");
    let proxy = ConversionPlan::load(&catalogue, &format!("ocsf.{class}.proxy_traffic"))?;
    let previous = if has_previous_converters(class) {
        eprintln!("preparing registered current and cumulative {class}");
        Some((
            ConversionPlan::load(&catalogue, &format!("ocsf.{class}.traffic"))?,
            ConversionPlan::load(&catalogue, &format!("ocsf.{class}.cumulative_traffic"))?,
        ))
    } else {
        None
    };
    Ok(Plans { proxy, previous })
}
fn source(case: &Value) -> Result<Value, Error> {
    let traffic: Value = serde_json::from_str(include_str!("fixture/source.json"))?;
    let mut raw = case["source"].clone();
    if has_previous_converters(
        case["source_class"]
            .as_str()
            .ok_or_else(|| Error::Invalid("source class".into()))?,
    ) {
        raw["traffic"] = traffic["traffic"].clone();
        raw["cumulative_traffic"] = traffic["cumulative_traffic"].clone();
    }
    raw["proxy_traffic"] = traffic["proxy_traffic"].clone();
    Ok(raw)
}
fn merge(out: &mut Value, extra: Value) -> Result<(), Error> {
    if let Value::Object(additions) = extra {
        if out.is_null() {
            *out = json!({});
        }
        let target = out
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("oracle object collision".into()))?;
        for (key, value) in additions {
            merge(target.entry(key).or_insert(Value::Null), value)?;
        }
    } else {
        *out = extra;
    }
    Ok(())
}
fn expected(context: &Value, current: bool, cumulative: bool, proxy: bool) -> Result<Value, Error> {
    let oracle: Value = serde_json::from_str(include_str!("fixture/expected.json"))?;
    let mut value = context.clone();
    if current {
        merge(
            &mut value,
            json!({
                "source":{"bytes":oracle["source"]["bytes"],"packets":oracle["source"]["packets"]},
                "destination":{"bytes":oracle["destination"]["bytes"],"packets":oracle["destination"]["packets"]},
                "network":oracle["network"],
                "event":{"ecspect":{"traffic_observation":oracle["event"]["ecspect"]["traffic_observation"]}},
                "ecspect":{"target":{"event":{"traffic_ref":"/event/ecspect/traffic_observation/0"}}}
            }),
        )?;
    }
    if cumulative {
        merge(
            &mut value,
            json!({
                "event":{"ecspect":{"cumulative_traffic_observation":oracle["event"]["ecspect"]["cumulative_traffic_observation"]}},
                "ecspect":{"target":{"event":{"cumulative_traffic_ref":"/event/ecspect/cumulative_traffic_observation/0"}}}
            }),
        )?;
    }
    if proxy {
        merge(
            &mut value,
            json!({
                "event":{"ecspect":{"proxy_traffic_observation":oracle["event"]["ecspect"]["proxy_traffic_observation"]}},
                "ecspect":{"target":{"event":{"proxy_traffic_ref":"/event/ecspect/proxy_traffic_observation/0"}}}
            }),
        )?;
    }
    Ok(value)
}
fn apply(plan: &ConversionPlan, raw: &[u8], context: &Value) -> Result<Value, Error> {
    let bytes = serde_json::to_vec(context)?;
    let result = plan.project(raw, &bytes)?;
    assert_eq!(result.original, raw);
    assert_eq!(result.context, bytes);
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid(format!("registered traffic result: {:?}", result.report)))?;
    assert_eq!(
        plan.project(raw, candidate.as_bytes())?
            .candidate
            .as_deref(),
        Some(candidate)
    );
    Ok(serde_json::from_str(candidate)?)
}
fn check_composition(plans: &Plans, case: &Value) -> Result<(), Error> {
    let raw = serde_json::to_vec(&source(case)?)?;
    let context = &case["context"];
    if let Some((current, cumulative)) = &plans.previous {
        let all = [current, cumulative, &plans.proxy];
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let mut result = context.clone();
            let mut present = [false; 3];
            for i in order {
                result = apply(all[i], &raw, &result)?;
                present[i] = true;
                assert_eq!(
                    result,
                    expected(context, present[0], present[1], present[2])?
                );
            }
        }
    } else {
        assert_eq!(
            apply(&plans.proxy, &raw, context)?,
            expected(context, false, false, true)?
        );
    }
    // Unknown class/activity does not erase a known, explicitly supplied action.
    if case["activity"] == 0 || case["activity"] == 99 {
        let mut context = context.clone();
        context["event"]["action"] = json!("vendor.proxy-session");
        assert_eq!(
            apply(&plans.proxy, &raw, &context)?,
            expected(&context, false, false, true)?
        );
    }
    Ok(())
}
fn check_absence_and_nonassociation(plans: &Plans, case: &Value) -> Result<usize, Error> {
    let prior = plans.previous.is_some();
    let context = expected(&case["context"], prior, prior, false)?;
    let absent = serde_json::to_vec(
        &json!({"class_uid":case["source"]["class_uid"],"activity_id":case["activity"]}),
    )?;
    assert_eq!(apply(&plans.proxy, &absent, &context)?, context);
    let mut count = 0;
    for variant in 0..4 {
        let mut source = source(case)?;
        match variant {
            0 => {
                let object = source
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("source".into()))?;
                for key in ["src_endpoint", "dst_endpoint", "proxy_endpoint"] {
                    object.remove(key);
                }
            }
            1 => {
                source["src_endpoint"] = json!({"ip":"198.51.100.20"});
                source["dst_endpoint"] = json!({"ip":"192.0.2.10"});
            }
            2 => {
                source["proxy_endpoint"] =
                    json!({"ip":"203.0.113.50","proxy_endpoint":{"ip":"203.0.113.60","port":3128}})
            }
            _ => {
                source["src_endpoint"] = json!({"ip":"203.0.113.90"});
                source["dst_endpoint"] = json!({"ip":"203.0.113.91"});
                source["proxy_endpoint"] = json!({"ip":"203.0.113.92"});
            }
        }
        let raw = serde_json::to_vec(&source)?;
        assert_eq!(
            apply(&plans.proxy, &raw, &context)?,
            expected(&case["context"], prior, prior, true)?
        );
        count += 1;
    }
    Ok(count)
}
fn check_refusals(plans: &Plans, case: &Value) -> Result<usize, Error> {
    let prior = plans.previous.is_some();
    let mut count = 0;
    for variant in 0..6 {
        let mut raw = source(case)?;
        let mut context = expected(&case["context"], prior, prior, false)?;
        match variant {
            0 => raw["proxy_traffic"] = Value::Null,
            1 => raw["proxy_traffic"] = json!([]),
            2 => raw["proxy_traffic"]["bytes"] = json!(-1),
            3 => raw["proxy_traffic"]["start_time_dt"] = json!("1970-01-01T00:00:04Z"),
            4 => {
                context["ecspect"]["target"]["event"]["proxy_traffic_ref"] =
                    json!("/event/ecspect/cumulative_traffic_observation/0")
            }
            _ => {
                context["event"]["ecspect"]["proxy_traffic_observation"] = expected(
                    &case["context"],
                    false,
                    false,
                    true,
                )?["event"]["ecspect"]["proxy_traffic_observation"]
                    .clone()
            }
        }
        let raw = serde_json::to_vec(&raw)?;
        let context = serde_json::to_vec(&context)?;
        let result = plans.proxy.project(&raw, &context)?;
        assert!(
            result.candidate.is_none(),
            "{}: activity {} variant {variant}",
            case["source_class"],
            case["activity"]
        );
        assert_eq!(result.original, raw);
        assert_eq!(result.context, context);
        count += 1;
    }
    Ok(count)
}
fn check_file_guards(plans: &Plans, case: &Value) -> Result<usize, Error> {
    if case["context"]["ecspect"]["class"] != "file" {
        return Ok(0);
    }
    let mut count = 0;
    for missing in ["file", "name"] {
        let mut context = case["context"].clone();
        let parent = if missing == "file" {
            &mut context
        } else {
            &mut context["file"]
        };
        parent
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("file context".into()))?
            .remove(missing);
        let context = serde_json::to_vec(&context)?;
        for raw in [
            source(case)?,
            json!({"class_uid":case["source"]["class_uid"],"activity_id":case["activity"]}),
        ] {
            let raw = serde_json::to_vec(&raw)?;
            let result = plans.proxy.project(&raw, &context)?;
            assert!(
                result.candidate.is_none(),
                "missing {missing} was fabricated"
            );
            assert_eq!(result.original, raw);
            assert_eq!(result.context, context);
            count += 1;
        }
    }
    Ok(count)
}
fn run(class: &str) -> Result<(), Error> {
    let cases = cases(class)?;
    let plans = prepare(class)?;
    assert_eq!(
        plans
            .proxy
            .source_descriptions()
            .keys()
            .filter(|p| *p == "proxy_traffic" || p.starts_with("proxy_traffic."))
            .count(),
        30
    );
    let mut refusals = 0;
    let mut nonassociations = 0;
    let mut file_refusals = 0;
    for case in &cases {
        check_composition(&plans, case)?;
        nonassociations += check_absence_and_nonassociation(&plans, case)?;
        refusals += check_refusals(&plans, case)?;
        file_refusals += check_file_guards(&plans, case)?;
    }
    assert_eq!(refusals, cases.len() * 6);
    assert_eq!(nonassociations, cases.len() * 4);
    assert_eq!(file_refusals, if class == "smb_activity" { 24 } else { 0 });
    eprintln!(
        "qualified {class}: {} contexts, {refusals} refusals, {nonassociations} nonassociations, {file_refusals} file refusals",
        cases.len()
    );
    Ok(())
}
macro_rules! class_tests {
    ($($class:ident),+ $(,)?) => {$(#[test] fn $class() -> Result<(), Error> { run(stringify!($class)) })+};
}
// Every class owns and releases its prepared plans within one test.
class_tests!(
    network_activity,
    dhcp_activity,
    dns_activity,
    ftp_activity,
    http_activity,
    network_file_activity,
    ntp_activity,
    rdp_activity,
    smb_activity,
    ssh_activity,
    tunnel_activity,
    web_resources_activity,
    web_resource_access_activity
);

#[test]
fn versioned_payload_counts_keep_original_source_and_distinct_transfer_counters()
-> Result<(), Error> {
    let catalogue = Catalogue::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let plan = ConversionPlan::load_for_release(
        &catalogue,
        "ocsf.network_activity.proxy_traffic",
        ecspect_core::conversion::OcsfRelease::V1_10_0,
    )?;
    let examples = cases("network_activity")?;
    let case = examples
        .first()
        .ok_or_else(|| Error::Invalid("missing traffic fixture".into()))?;
    let mut event = source(case)?;
    event["metadata"]["version"] = json!("1.10.0");
    let context = serde_json::to_vec(&case["context"])?;
    let control_bytes = serde_json::to_vec(&event)?;
    let control = plan.project(&control_bytes, &context)?;
    assert!(control.candidate.is_some());
    assert!(
        control
            .report
            .source_owned_groups
            .iter()
            .all(|group| group.advisories.is_empty())
    );
    event["proxy_traffic"]["data_bytes"] = json!(9007199254740993_u64);
    event["proxy_traffic"]["data_bytes_in"] = json!(1);
    event["proxy_traffic"]["data_bytes_out"] = json!(0);
    let bytes = serde_json::to_vec(&event)?;
    let converted = plan.project(&bytes, &context)?;
    assert_eq!(converted.candidate, control.candidate);
    assert_eq!(converted.original, bytes);
    let pointers: std::collections::BTreeSet<_> = converted
        .report
        .source_owned_groups
        .iter()
        .flat_map(|group| &group.advisories)
        .map(|advisory| {
            assert_eq!(advisory.id, "unconverted_source_member");
            assert_eq!(advisory.source_object, "network_traffic");
            advisory.source_pointer.as_str()
        })
        .collect();
    assert_eq!(
        pointers,
        [
            "/proxy_traffic/data_bytes",
            "/proxy_traffic/data_bytes_in",
            "/proxy_traffic/data_bytes_out"
        ]
        .into()
    );
    Ok(())
}
