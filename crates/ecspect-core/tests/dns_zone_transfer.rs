//! Release-bound DNS transfer headers and occurrence-preserving authority records.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, OcsfRelease},
};
use serde_json::{Value, json};
use std::path::Path;

fn topology(activity: u64) -> Value {
    let name = match activity {
        1 => "query",
        2 => "response",
        3 => "traffic",
        4 => "zone_transfer",
        _ => {
            let reason = if activity == 0 {
                "unknown_value"
            } else {
                "unsupported"
            };
            return json!({
                "@timestamp":"2026-01-01T00:00:00.000Z",
                "event":{"kind":"event","dataset":"qualification.dns","ecspect":{"dns":{"primary_role":"dns"}}},
                "ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id","reason":reason}]}},
            });
        }
    };
    json!({
        "@timestamp":"2026-01-01T00:00:00.000Z",
        "event":{"kind":"event","category":["network"],"dataset":"qualification.dns"},
        "ecspect":{"class":"dns","activity":name},
        "network":{"protocol":"dns"},
    })
}

fn candidate(plan: &ConversionPlan, source: &Value, context: &Value) -> Result<Value, Error> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let projected = plan.project(&source, &context)?;
    assert_eq!(projected.original, source);
    assert_eq!(projected.context, context);
    let output = projected.candidate.as_deref().ok_or_else(|| {
        Error::Invalid(format!(
            "unexpected projection refusal: {:?}",
            projected.report
        ))
    })?;
    assert!(
        projected
            .report
            .target_validation
            .as_ref()
            .is_some_and(|r| r.structure_valid())
    );
    let retry = plan.project(&source, output.as_bytes())?;
    assert_eq!(retry.candidate.as_deref(), Some(output));
    serde_json::from_str(output).map_err(Into::into)
}

fn refused(plan: &ConversionPlan, source: &Value, context: &Value) -> Result<(), Error> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let projection = plan.project(&source, &context)?;
    assert_eq!(projection.original, source);
    assert_eq!(projection.context, context);
    assert!(projection.candidate.is_none());
    assert!(projection.report.refusal.is_some());
    Ok(())
}

#[test]
fn transfer_apex_authority_and_response_keep_their_owners() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let ids = [
        "ocsf.dns_zone_transfer_activity.zone_name",
        "ocsf.dns_zone_transfer_activity.authority",
        "ocsf.dns_zone_transfer_activity.response_code",
    ];
    assert!(ConversionPlan::load_for_release(&catalogue, ids[0], OcsfRelease::V1_9_0).is_err());
    let plans = ConversionPlan::load_many_for_release(&catalogue, &ids, OcsfRelease::V1_10_0)?;
    let [zone, authority, response] = plans.as_slice() else {
        return Err(Error::Invalid(
            "expected three DNS transfer projections".into(),
        ));
    };
    for activity in [0, 1, 2, 3, 4, 99] {
        let base = topology(activity);
        let source = json!({"class_uid":4015,"category_uid":4,"activity_id":activity,
            "type_uid":401500+activity,"dns_zone":"MiXeD.example."});
        let output = candidate(zone, &source, &base)?;
        assert_eq!(
            output.pointer("/dns/question/name"),
            Some(&json!("MiXeD.example."))
        );
        assert_eq!(output["ecspect"], base["ecspect"]);
    }
    for source in [
        json!({"class_uid":4003,"activity_id":2,"dns_zone":"different.class."}),
        json!({"class_uid":4015,"activity_id":2,"type_uid":401501}),
        json!({"class_uid":4015,"activity_id":2,"dns_zone":["incorrect-shape"]}),
    ] {
        refused(zone, &source, &topology(2))?;
    }
    let request = json!({"class_uid":4015,"activity_id":1,"dns_zone":"example."});
    refused(zone, &request, &topology(2))?;
    let mut conflict = topology(1);
    conflict["dns"] = json!({"question":{"name":"another.example."}});
    refused(zone, &request, &conflict)?;

    let rr =
        json!({"hostname":"example.","class":"IN","type":"NS","rdata":"ns.example.","ttl":300});
    let source = json!({"class_uid":4015,"activity_id":2,"authority":[rr,rr],"records":[rr]});
    let evidence = candidate(authority, &source, &topology(2))?;
    let owners = &evidence["ecspect"]["target"]["dns_supplementary_record"];
    assert_eq!(owners.as_array().map(Vec::len), Some(2));
    assert_eq!(owners[0], owners[1]);
    assert_eq!(owners[0]["section"], "authority");
    assert_eq!(owners[0]["ttl_decimal"], "300");
    assert_eq!(
        evidence["event"]["ecspect"]["dns"]["authority_refs"],
        json!([
            "/ecspect/target/dns_supplementary_record/0",
            "/ecspect/target/dns_supplementary_record/1"
        ])
    );
    assert!(evidence.pointer("/dns/answers").is_none());

    let mut anchored = topology(2);
    anchored["dns"] = json!({"ecspect":{"header":[{"layout":"answer"},{"layout":"event"}]}});
    anchored["event"]["ecspect"] = json!({"dns":{"header_ref":"/dns/ecspect/header/1"}});
    for (code, label, expected, group) in [
        (5, "Refused", Some("REFUSED"), None),
        (24, "Unassigned", None, Some("unassigned")),
        (25, "Reserved", None, Some("reserved")),
        (99, "Vendor policy result", None, None),
    ] {
        let source = json!({"class_uid":4015,"activity_id":2,"rcode_id":code,"rcode":label});
        let output = candidate(response, &source, &anchored)?;
        assert_eq!(
            output.pointer("/dns/response_code").and_then(Value::as_str),
            expected
        );
        assert_eq!(
            output.pointer("/dns/ecspect/header/0"),
            anchored.pointer("/dns/ecspect/header/0")
        );
        let header = &output["dns"]["ecspect"]["header"][1];
        assert_eq!(header["response_code_label"], label);
        assert_eq!(
            header.get("response_code_group").and_then(Value::as_str),
            group
        );
        assert_eq!(
            header.get("unmapped_response_code").and_then(Value::as_u64),
            (code == 99).then_some(99)
        );
    }
    for fields in [
        json!({"rcode_id":99}),
        json!({"rcode_id":5,"rcode":"NoError"}),
        json!({"rcode_id":12}),
        json!({"rcode_id":"5"}),
    ] {
        let mut source = fields;
        source["class_uid"] = json!(4015);
        source["activity_id"] = json!(2);
        refused(response, &source, &anchored)?;
    }
    let source = json!({"class_uid":4015,"activity_id":2,"rcode_id":5});
    refused(response, &source, &topology(2))?;
    anchored["event"]["ecspect"]["dns"]["header_ref"] = json!("/dns/ecspect/header/0");
    refused(response, &source, &anchored)?;
    Ok(())
}

#[test]
fn transfer_summary_keeps_aggregation_control_and_peers_separate() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let ids = [
        "ocsf.dns_zone_transfer_activity.event_fields",
        "ocsf.dns_zone_transfer_activity.control_fields",
        "ocsf.dns_zone_transfer_activity.network_fields",
        "ocsf.dns_zone_transfer_activity.peers",
    ];
    let plans = ConversionPlan::load_many_for_release(&catalogue, &ids, OcsfRelease::V1_10_0)?;
    let [timing, control, network, peers] = plans.as_slice() else {
        return Err(Error::Invalid(
            "expected four DNS summary projections".into(),
        ));
    };
    let base = topology(4);
    let aggregate = json!({
        "class_uid":4015,"activity_id":4,"time":1767225600000u64,"time_dt":"2026-01-01T00:00:00Z",
        "timezone_offset":60,"count":3,"num_records":20,
        "start_time":1767225600000u64,"end_time":1767225600015u64,"duration":15,"raw_data_size":930,
    });
    let event = candidate(timing, &aggregate, &base)?;
    assert_eq!(event["event"]["duration"], 15_000_000);
    assert_eq!(event["event"]["timezone"], "+01:00");
    assert_eq!(event["event"]["ecspect"]["aggregation"]["count"], 3);
    assert_eq!(event["event"]["ecspect"]["original"]["size"], 930);
    assert!(event.pointer("/dns/answers").is_none());
    let mut invalid_window = aggregate;
    invalid_window["duration"] = json!(16);
    refused(timing, &invalid_window, &base)?;

    let assessed = json!({
        "class_uid":4015,"activity_id":4,"severity_id":4,"severity":"High","is_alert":false,
        "confidence_id":3,"confidence":"High","risk_level_id":1,"risk_level":"Low",
        "risk_details":"Policy α","risk_score":18_446_744_073_709_551_615u64,
        "status_id":2,"status":"Failure","status_code":"00AF",
    });
    let event = candidate(control, &assessed, &base)?;
    assert_eq!(event["event"]["severity"], 4);
    assert_eq!(event["log"]["level"], "High");
    assert_eq!(event["event"]["outcome"], "failure");
    assert_eq!(
        event.pointer("/event/ecspect/result/status_code"),
        Some(&json!("00AF"))
    );
    assert_eq!(
        event.pointer("/event/ecspect/security_control/is_alert"),
        Some(&json!(false))
    );
    assert_eq!(
        event.pointer("/event/ecspect/security_control/risk_details"),
        Some(&json!("Policy α"))
    );
    assert_eq!(
        event.pointer("/event/ecspect/security_control/reported_risk_score_decimal"),
        Some(&json!("18446744073709551615"))
    );
    assert!(
        event
            .pointer("/event/ecspect/security_control/reported_risk_score")
            .is_none()
    );
    assert!(event.pointer("/dns/response_code").is_none());

    let observation = json!({
        "class_uid":4015,"activity_id":4,"app_protocol_name":"DNS","app_name":"ZoneAgent",
        "observation_point_id":3,"observation_point":"Neither",
        "network_observation_point":{"ip":"192.0.2.90","hostname":"tap.example."},
    });
    let event = candidate(network, &observation, &base)?;
    assert_eq!(
        event.pointer("/network/application"),
        Some(&json!("zoneagent"))
    );
    assert_eq!(
        event.pointer("/event/ecspect/network_observation/endpoint/ip"),
        Some(&json!("192.0.2.90"))
    );
    assert!(event.get("source").is_none() && event.get("destination").is_none());
    let mut wrong_leg = observation;
    wrong_leg["observation_point_id"] = json!(1);
    wrong_leg["observation_point"] = json!("Source");
    refused(network, &wrong_leg, &base)?;

    let endpoints = json!({"class_uid":4015,"activity_id":4,
        "src_endpoint":{"ip":"192.0.2.11","port":53215},"dst_endpoint":{"ip":"192.0.2.11","port":53}});
    let event = candidate(peers, &endpoints, &base)?;
    assert_eq!(event["source"]["port"], 53215);
    assert_eq!(event["destination"]["port"], 53);
    assert_ne!(
        event.pointer("/ecspect/target/event/src_endpoint_ref"),
        event.pointer("/ecspect/target/event/dst_endpoint_ref")
    );
    Ok(())
}

#[test]
fn deprecated_proxy_and_successor_remain_distinct_on_the_transfer_connection() -> Result<(), Error>
{
    use ecspect_core::conversion::FreshRecordPreconditions;
    use sha2::{Digest, Sha256};
    use std::collections::BTreeMap;

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load_for_release(
        &catalogue,
        "ocsf.dns_zone_transfer_activity.proxy_connection_info",
        OcsfRelease::V1_10_0,
    )?;
    let mut base = topology(4);
    base["ecspect"]["target"] = json!({"network_proxy":{"primary_ref":"/related"}});
    base["related"] = json!({"hosts":["relay.example."],"ip":["192.0.2.10"],
        "ecspect":{"proxy":{"context":"proxy_address","layout":"hostname_address"}}});
    let context = serde_json::to_vec(&base)?;
    let digest = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };

    let matching = json!({"ip":"192.0.2.10","hostname":"relay.example."});
    let different = json!({"ip":"192.0.2.11","hostname":"other.example."});
    let mut accepted_with_legacy = None;
    for (legacy, successor, accepted) in [
        (Some(&matching), None, true),
        (Some(&matching), Some(&matching), true),
        (Some(&matching), Some(&different), true),
        (None, Some(&different), true),
        (Some(&different), Some(&matching), false),
    ] {
        let mut input = json!({"class_uid":4015,"activity_id":4,
            "proxy_connection_info":{"uid":"connection-a","direction_id":1}});
        if let Some(value) = legacy {
            input["proxy"] = value.clone();
        }
        if let Some(value) = successor {
            input["proxy_endpoint"] = value.clone();
        }
        let source = serde_json::to_vec(&input)?;
        let hashes = FreshRecordPreconditions {
            source_sha256: digest(&source),
            context_sha256: digest(&context),
        };
        let projection =
            plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&hashes))?;
        assert_eq!(projection.original, source);
        assert_eq!(projection.context, context);
        assert_eq!(
            projection.candidate.is_some(),
            accepted,
            "{:?}",
            projection.report
        );
        if accepted && legacy.is_some() {
            if let Some(previous) = &accepted_with_legacy {
                assert_eq!(&projection.candidate, previous);
            } else {
                accepted_with_legacy = Some(projection.candidate.clone());
            }
        }
        if !accepted {
            assert_eq!(
                serde_json::to_value(projection.report.refusal)?,
                "source_context_identity"
            );
        }
    }
    Ok(())
}
