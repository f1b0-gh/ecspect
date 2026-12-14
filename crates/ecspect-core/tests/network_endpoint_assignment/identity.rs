//! Required peer evidence is checked before scalar projections, on original inputs.
use super::*;

fn report(input: &Value, context: &Value) -> Result<Value, Error> {
    let raw = serde_json::to_vec(input)?;
    let independent = serde_json::to_vec(context)?;
    let projected = plan()?.project(&raw, &independent)?;
    assert!(projected.candidate.is_none());
    assert_eq!(projected.original, raw);
    assert_eq!(projected.context, independent);
    assert_eq!(
        serde_json::to_value(&projected.report.refusal)?,
        json!("source_context_identity")
    );
    serde_json::to_value(projected.report).map_err(Error::from)
}

#[test]
fn identity_accepts_ipv6_and_explicit_non_ip_witnesses_without_erasing_originals()
-> Result<(), Error> {
    for (activity, action) in ROUTES {
        for hostname in [false, true] {
            let mut input = source(activity, Some(json!(true)));
            let mut independent = context(activity, action);
            for (raw_owner, native_owner, address) in [
                ("src_endpoint", "source", "2001:db8::1"),
                ("dst_endpoint", "destination", "2001:db8::2"),
            ] {
                if hostname {
                    input[raw_owner] = json!({"hostname":format!("{raw_owner}.example")});
                    independent[native_owner] = json!({"domain":format!("{raw_owner}.example")});
                } else {
                    input[raw_owner]["ip"] = json!(address);
                    independent[native_owner]["ip"] = json!(if native_owner == "source" {
                        "2001:0db8:0:0:0:0:0:1"
                    } else {
                        "2001:0db8:0:0:0:0:0:2"
                    });
                }
            }
            let raw = serde_json::to_vec(&input)?;
            let bytes = serde_json::to_vec(&independent)?;
            let projected = plan()?.project(&raw, &bytes)?;
            let result = projected
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", projected.report)))?;
            let value: Value = serde_json::from_str(result)?;
            assert_eq!(value["source"], independent["source"]);
            assert_eq!(value["destination"], independent["destination"]);
            assert_eq!(value["event"]["sequence"], json!(9007199254740993_u64));
            assert_eq!(projected.original, raw);
            assert_eq!(projected.context, bytes);
            let checks = serde_json::to_value(&projected.report)?;
            assert_eq!(
                checks["identity_verifications"].as_array().map(Vec::len),
                Some(2)
            );
            assert_eq!(
                plan()?
                    .project(&raw, result.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(result)
            );
        }
    }
    Ok(())
}

#[test]
fn identity_refusals_distinguish_missing_malformed_and_conflicting_evidence() -> Result<(), Error> {
    let input = source(1, Some(json!(true)));
    let independent = context(1, "connection_open");
    for (field, changed, reason) in [
        ("ip", json!("203.0.113.9"), "conflict"),
        ("ip", json!(null), "source_malformed"),
        ("port", json!(9007199254740993_u64), "source_malformed"),
        ("port", json!(-1), "source_malformed"),
        ("port", json!(443.5), "source_malformed"),
    ] {
        let mut altered = input.clone();
        altered["src_endpoint"][field] = changed;
        let refused = report(&altered, &independent)?;
        assert_eq!(refused["identity_failure"]["reason"], json!(reason));
        assert_eq!(
            refused["identity_failure"]["source_path"],
            json!(format!("src_endpoint.{field}"))
        );
        assert_eq!(
            refused["identity_failure"]["target_path"],
            json!(format!("source.{field}"))
        );
        assert!(!serde_json::to_string(&refused)?.contains("203.0.113.9"));
    }
    let mut missing = input.clone();
    missing["src_endpoint"] = json!({"port":45678});
    assert_eq!(
        report(&missing, &independent)?["identity_failure"]["reason"],
        json!("missing")
    );
    for shape in [
        json!(null),
        json!([]),
        json!([{"ip":"192.0.2.20","port":45678}]),
    ] {
        let mut altered = independent.clone();
        altered["source"] = shape;
        assert_eq!(
            report(&input, &altered)?["identity_failure"]["reason"],
            json!("context_malformed")
        );
    }
    // One agreeing witness cannot hide a contradictory second witness.
    let mut declared = input.clone();
    declared["src_endpoint"]["hostname"] = json!("first.example");
    let mut mismatch = independent.clone();
    mismatch["source"]["domain"] = json!("second.example");
    assert_eq!(
        report(&declared, &mismatch)?["identity_failure"]["reason"],
        json!("conflict")
    );
    Ok(())
}

#[test]
fn absent_role_does_not_invent_identity_but_unknown_other_and_labels_stay_bound()
-> Result<(), Error> {
    let independent = context(1, "connection_open");
    let empty = json!({"class_uid":4001,"activity_id":1});
    let raw = serde_json::to_vec(&empty)?;
    let bytes = serde_json::to_vec(&independent)?;
    let result = plan()?.project(&raw, &bytes)?;
    assert_eq!(
        result
            .candidate
            .as_deref()
            .map(serde_json::from_str::<Value>)
            .transpose()?,
        Some(independent.clone())
    );
    assert!(
        serde_json::to_value(&result.report)?
            .get("identity_verifications")
            .is_none()
    );
    for assertion in [
        json!({"initiator_id":0}),
        json!({"initiator_id":99,"initiator":"relay"}),
        json!({"initiator":"uninterpreted"}),
        json!({"is_src_dst_assignment_known":false}),
    ] {
        let mut input = empty.clone();
        for (key, value) in assertion
            .as_object()
            .ok_or_else(|| Error::Invalid("fixture object required".into()))?
        {
            input[key] = value.clone();
        }
        assert_eq!(
            report(&input, &independent)?["identity_failure"]["reason"],
            json!("missing")
        );
    }
    Ok(())
}
