//! Every class exercises current/cumulative composition with independent oracles.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::path::Path;
fn plans(class: &str) -> Result<(ConversionPlan, ConversionPlan), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let cumulative = ConversionPlan::load(&catalogue, &format!("ocsf.{class}.cumulative_traffic"))?;
    let current = ConversionPlan::load(&catalogue, &format!("ocsf.{class}.traffic"))?;
    Ok((current, cumulative))
}
fn expected_count(class: &str) -> Result<usize, Error> {
    match class {
        "network_activity" | "ntp_activity" | "ssh_activity" => Ok(9),
        "dhcp_activity" => Ok(11),
        "dns_activity" => Ok(5),
        "ftp_activity" | "smb_activity" => Ok(8),
        "http_activity" => Ok(42),
        "network_file_activity" => Ok(18),
        "rdp_activity" => Ok(10),
        _ => Err(Error::Invalid("class outside the ten-class matrix".into())),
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
    let additional: Vec<Value> = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/network_traffic/network-traffic-propagation/cases.json"
    )))?;
    assert_eq!(additional.len(), 120);
    all.extend(additional);
    let expected = expected_count(class)?;
    let selected: Vec<_> = all
        .into_iter()
        .filter(|c| c["source_class"] == class)
        .collect();
    assert_eq!(selected.len(), expected);
    Ok(selected)
}
fn source(case: &Value) -> Result<Value, Error> {
    let traffic: Value = serde_json::from_str(include_str!("fixture/source.json"))?;
    let mut raw = case["source"].clone();
    raw["traffic"] = traffic["traffic"].clone();
    raw["cumulative_traffic"] = traffic["cumulative_traffic"].clone();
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
fn expected(context: &Value, current: bool, cumulative: bool) -> Result<Value, Error> {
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
    Ok(value)
}
fn apply(plan: &ConversionPlan, raw: &[u8], context: &Value) -> Result<Value, Error> {
    let bytes = serde_json::to_vec(context)?;
    let result = plan.project(raw, &bytes)?;
    assert_eq!(result.original, raw);
    assert_eq!(result.context, bytes);
    let candidate = result.candidate.as_deref().ok_or_else(|| {
        Error::Invalid(format!("registered cumulative result: {:?}", result.report))
    })?;
    assert_eq!(
        plan.project(raw, candidate.as_bytes())?
            .candidate
            .as_deref(),
        Some(candidate)
    );
    Ok(serde_json::from_str(candidate)?)
}
fn class_preserves_both_orders_and_replay_in_all_native_contexts(
    class: &str,
    prepared: &(ConversionPlan, ConversionPlan),
) -> Result<(), Error> {
    let (current, cumulative) = prepared;
    let all = cases(class)?;
    assert_eq!(all.len(), expected_count(class)?);
    assert_eq!(
        cumulative
            .source_descriptions()
            .keys()
            .filter(|p| *p == "cumulative_traffic" || p.starts_with("cumulative_traffic."))
            .count(),
        30
    );
    for case in all {
        let raw = serde_json::to_vec(&source(&case)?)?;
        let context = &case["context"];
        let current_only = apply(current, &raw, context)?;
        assert_eq!(current_only, expected(context, true, false)?);
        let first_current = apply(cumulative, &raw, &current_only)?;
        assert_eq!(first_current, expected(context, true, true)?);
        let cumulative_only = apply(cumulative, &raw, context)?;
        assert_eq!(cumulative_only, expected(context, false, true)?);
        let first_cumulative = apply(current, &raw, &cumulative_only)?;
        assert_eq!(first_cumulative, first_current);
        assert_eq!(
            apply(cumulative, &raw, &first_cumulative)?,
            first_cumulative
        );
    }
    Ok(())
}
fn absent_cumulative_traffic_preserves_the_independent_current_observation(
    class: &str,
    prepared: &(ConversionPlan, ConversionPlan),
) -> Result<(), Error> {
    let (_, cumulative) = prepared;
    for case in cases(class)? {
        let raw = serde_json::to_vec(
            &json!({"class_uid":case["source"]["class_uid"],"activity_id":case["activity"]}),
        )?;
        let context = expected(&case["context"], true, false)?;
        assert_eq!(apply(cumulative, &raw, &context)?, context);
    }
    Ok(())
}
fn bad_cumulative_values_peers_and_cross_owner_references_refuse_atomically(
    class: &str,
    prepared: &(ConversionPlan, ConversionPlan),
) -> Result<(), Error> {
    let (_, cumulative) = prepared;
    let mut refusals = 0;
    for case in cases(class)? {
        for change in 0..6 {
            let mut raw = source(&case)?;
            let mut context = expected(&case["context"], true, false)?;
            match change {
                0 => raw["cumulative_traffic"] = Value::Null,
                1 => raw["cumulative_traffic"]["bytes"] = json!(-1),
                2 => raw["src_endpoint"]["ip"] = json!("203.0.113.99"),
                3 => raw["dst_endpoint"]["ip"] = json!("203.0.113.99"),
                4 => context["source"] = json!([{"ip":"192.0.2.10"}]),
                _ => {
                    context["ecspect"]["target"]["event"]["cumulative_traffic_ref"] =
                        json!("/event/ecspect/traffic_observation/0")
                }
            }
            let raw = serde_json::to_vec(&raw)?;
            let context = serde_json::to_vec(&context)?;
            let result = cumulative.project(&raw, &context)?;
            assert!(
                result.candidate.is_none(),
                "activity {} change {change}",
                case["activity"]
            );
            assert_eq!(result.original, raw);
            assert_eq!(result.context, context);
            refusals += 1;
        }
    }
    assert_eq!(refusals, 6 * expected_count(class)?);
    Ok(())
}

fn absent_current_preserves_the_independent_cumulative_observation(
    class: &str,
    prepared: &(ConversionPlan, ConversionPlan),
) -> Result<(), Error> {
    let (current, _) = prepared;
    for case in cases(class)? {
        let raw = serde_json::to_vec(
            &json!({"class_uid":case["source"]["class_uid"],"activity_id":case["activity"]}),
        )?;
        let context = expected(&case["context"], false, true)?;
        assert_eq!(apply(current, &raw, &context)?, context);
    }
    Ok(())
}
fn cumulative_file_routes_require_independent_file_and_name(
    class: &str,
    prepared: &(ConversionPlan, ConversionPlan),
) -> Result<(), Error> {
    let (_, cumulative) = prepared;
    let mut refusals = 0;
    for case in cases(class)? {
        if case["context"]["ecspect"]["class"] != "file" {
            continue;
        }
        for missing in ["file", "name"] {
            let mut context = case["context"].clone();
            let parent = if missing == "file" {
                &mut context
            } else {
                &mut context["file"]
            };
            parent
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("file context object".into()))?
                .remove(missing);
            let bytes = serde_json::to_vec(&context)?;
            for raw in [
                source(&case)?,
                json!({"class_uid":case["source"]["class_uid"],"activity_id":case["activity"]}),
            ] {
                let raw = serde_json::to_vec(&raw)?;
                let result = cumulative.project(&raw, &bytes)?;
                assert!(
                    result.candidate.is_none(),
                    "missing {missing} was fabricated"
                );
                assert_eq!(result.original, raw);
                assert_eq!(result.context, bytes);
                refusals += 1;
            }
        }
    }
    assert_eq!(refusals, if class == "smb_activity" { 24 } else { 0 });
    Ok(())
}

fn qualify_class(class: &str) -> Result<(), Error> {
    let prepared = plans(class)?;
    class_preserves_both_orders_and_replay_in_all_native_contexts(class, &prepared)?;
    absent_cumulative_traffic_preserves_the_independent_current_observation(class, &prepared)?;
    bad_cumulative_values_peers_and_cross_owner_references_refuse_atomically(class, &prepared)?;
    absent_current_preserves_the_independent_cumulative_observation(class, &prepared)?;
    cumulative_file_routes_require_independent_file_and_name(class, &prepared)?;
    Ok(())
}
macro_rules! qualify { ($($name:ident),+ $(,)?) => { $(#[test] fn $name() -> Result<(), Error> { qualify_class(stringify!($name)) })+ }; }
qualify!(
    network_activity,
    dhcp_activity,
    dns_activity,
    ftp_activity,
    http_activity,
    network_file_activity,
    ntp_activity,
    rdp_activity,
    smb_activity,
    ssh_activity
);
