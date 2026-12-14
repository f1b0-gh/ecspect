//! Independent source-ID/caption oracle and coexistence policy, on every activity.
use super::*;

fn input(activity: u64, id: Option<Value>, label: Option<Value>, flag: Option<bool>) -> Value {
    let mut input = source(activity, flag.map(|flag| json!(flag)));
    if let Some(id) = id {
        input["initiator_id"] = id;
    }
    if let Some(label) = label {
        input["initiator"] = label;
    }
    input
}

fn accepted(input: &Value, context: &Value, network: Value) -> Result<(), Error> {
    let raw = serde_json::to_vec(input)?;
    let independent = serde_json::to_vec(context)?;
    let result = plan()?.project(&raw, &independent)?;
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
    let mut expected = context.clone();
    if network != json!({}) {
        expected["event"]["ecspect"]["network"] = network;
    }
    assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
    assert_eq!(result.original, raw);
    assert_eq!(result.context, independent);
    assert!(!result.report.complete_source_conversion);
    let replay = plan()?.project(&raw, candidate.as_bytes())?;
    assert_eq!(replay.candidate.as_deref(), Some(candidate));
    Ok(())
}

#[test]
fn enum_absence_zero_known_and_other_preserve_meaning_without_swapping_peers() -> Result<(), Error>
{
    for (activity, action) in ROUTES {
        let context = context(activity, action);
        for (id, label, expected) in [
            (None, None, json!({})),
            (
                None,
                Some("uninterpreted label"),
                json!({"initiator_label":"uninterpreted label"}),
            ),
            (None, Some(""), json!({"initiator_label":""})),
            (Some(0), None, json!({"initiator":"unknown"})),
            (
                Some(0),
                Some("Unknown"),
                json!({"initiator":"unknown","initiator_label":"Unknown"}),
            ),
            (Some(1), None, json!({"initiator":"source"})),
            (
                Some(1),
                Some("Source Endpoint"),
                json!({"initiator":"source","initiator_label":"Source Endpoint"}),
            ),
            (Some(2), None, json!({"initiator":"destination"})),
            (
                Some(2),
                Some("Destination Endpoint"),
                json!({"initiator":"destination","initiator_label":"Destination Endpoint"}),
            ),
            (
                Some(99),
                Some("vendor-specific relay"),
                json!({"unmapped_initiator_code":99,"initiator_label":"vendor-specific relay"}),
            ),
        ] {
            accepted(
                &input(
                    activity,
                    id.map(|id| json!(id)),
                    label.map(|label| json!(label)),
                    None,
                ),
                &context,
                expected,
            )?;
        }
    }
    Ok(())
}

#[test]
fn complete_boolean_enum_matrix_refuses_conflicts_and_unproven_other_compatibility()
-> Result<(), Error> {
    for (activity, action) in ROUTES {
        let context = context(activity, action);
        for (flag, id, label, valid) in [
            (false, 0, "Unknown", true),
            (false, 1, "Source Endpoint", false),
            (false, 2, "Destination Endpoint", false),
            (false, 99, "vendor-specific relay", false),
            (true, 0, "Unknown", false),
            (true, 1, "Source Endpoint", true),
            (true, 2, "Destination Endpoint", false),
            (true, 99, "vendor-specific relay", false),
        ] {
            let input = input(activity, Some(json!(id)), Some(json!(label)), Some(flag));
            if valid {
                accepted(
                    &input,
                    &context,
                    json!({"source_destination_assignment_known":flag,
                    "initiator":if flag {"source"} else {"unknown"}, "initiator_label":label}),
                )?;
            } else {
                refuse(&input, &context, "target_invalid")?;
            }
        }
    }
    Ok(())
}

#[test]
fn scalar_types_captions_and_other_explanation_are_checked() -> Result<(), Error> {
    for (activity, action) in ROUTES {
        let context = context(activity, action);
        for (id, label) in [
            (Some(json!(null)), None),
            (Some(json!(true)), None),
            (Some(json!("1")), None),
            (Some(json!(-1)), None),
            (Some(json!(1.5)), None),
            (Some(json!(3)), None),
            (Some(json!([])), None),
            (Some(json!({})), None),
            (None, Some(json!(null))),
            (Some(json!(1)), Some(json!(42))),
            (Some(json!(0)), Some(json!("unknown"))),
            (Some(json!(1)), Some(json!("Destination Endpoint"))),
            (Some(json!(99)), None),
            (Some(json!(99)), Some(json!("   "))),
        ] {
            refuse(&input(activity, id, label, None), &context, "source_value")?;
        }
    }
    Ok(())
}

#[test]
fn stale_targets_cannot_override_declared_initiator_or_invent_a_missing_fact() -> Result<(), Error>
{
    for (activity, action) in ROUTES {
        let context = context(activity, action);
        let mut stale = context.clone();
        stale["event"]["ecspect"]["network"] = json!({"initiator":"destination"});
        refuse(
            &input(activity, Some(json!(1)), None, None),
            &stale,
            "target_conflict",
        )?;
        refuse(
            &input(activity, None, None, None),
            &stale,
            "target_without_source",
        )?;
        let mut stale_label = context.clone();
        stale_label["event"]["ecspect"]["network"] = json!({"initiator_label":"fabricated"});
        refuse(
            &input(
                activity,
                Some(json!(1)),
                Some(json!("Source Endpoint")),
                None,
            ),
            &stale_label,
            "target_conflict",
        )?;
    }
    Ok(())
}
