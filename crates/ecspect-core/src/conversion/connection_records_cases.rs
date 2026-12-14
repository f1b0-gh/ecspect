//! Independent branch expectations; never read the converter's Nickel tables.
use super::*;
use crate::conversion::hash;
use serde_json::{Value, json};

pub(super) fn check_branches(
    plan: &ConnectionRecordPlan<'_>,
    fixture: &Value,
    reference: &Value,
) -> Result<(), Error> {
    let project = |source: &Value, context: &Value| -> Result<Value, Error> {
        let source = serde_json::to_vec(source)?;
        let context = serde_json::to_vec(context)?;
        let result = plan
            .project(
                &source,
                &context,
                &FreshRecordPreconditions {
                    source_sha256: hash(&source),
                    context_sha256: hash(&context),
                },
            )
            .map_err(|r| Error::Invalid(format!("branch conversion: {r:?}")))?;
        Ok(serde_json::from_str(&result.candidate)?)
    };
    let mut cases = 0;
    for (code, target) in [
        (0, None),
        (1, Some("inbound")),
        (2, Some("outbound")),
        (3, Some("internal")),
        (4, None),
        (99, None),
    ] {
        let mut source = fixture["source"].clone();
        let mut expected = fixture["expected"].clone();
        source["connection_info"]["direction_id"] = json!(code);
        let label = if code == 99 {
            json!("producer direction")
        } else {
            reference["objects"]["network_connection_info"]["attributes"]["direction_id"]["enum"]
                [code.to_string()]["caption"]
                .clone()
        };
        source["connection_info"]["direction"] = label.clone();
        let o = &mut expected["ecspect"]["target"]["connection_observation"][0];
        o.as_object_mut()
            .ok_or_else(|| invalid("observation"))?
            .remove("direction_local");
        o["direction_label"] = label;
        if let Some(value) = target {
            o["direction_ref"] = json!("/network/direction");
            expected["network"]["direction"] = json!(value);
        } else if code == 4 {
            o["direction_local"] = json!(true);
        } else {
            o["direction_unmapped_code"] = json!(code);
        }
        assert_eq!(
            project(&source, &fixture["context"])?,
            expected,
            "direction {code}"
        );
        cases += 1;
    }
    for (code, target) in [
        (0, None),
        (1, Some("localhost")),
        (2, Some("internal")),
        (3, Some("external")),
        (4, Some("same_vpc")),
        (5, Some("internet_vpc_gateway")),
        (6, Some("virtual_private_gateway")),
        (7, Some("intra_region_vpc")),
        (8, Some("inter_region_vpc")),
        (9, Some("local_gateway")),
        (10, Some("gateway_vpc")),
        (11, Some("internet_gateway")),
        (99, None),
    ] {
        let mut source = fixture["source"].clone();
        let mut expected = fixture["expected"].clone();
        source["connection_info"]["boundary_id"] = json!(code);
        let label = if code == 99 {
            json!("producer boundary")
        } else {
            reference["objects"]["network_connection_info"]["attributes"]["boundary_id"]["enum"]
                [code.to_string()]["caption"]
                .clone()
        };
        source["connection_info"]["boundary"] = label.clone();
        let o = &mut expected["ecspect"]["target"]["connection_observation"][0];
        o["boundary_label"] = label;
        if let Some(value) = target {
            o.as_object_mut()
                .ok_or_else(|| invalid("observation"))?
                .remove("boundary_unmapped_code");
            o["boundary"] = json!(value);
        } else {
            o["boundary_unmapped_code"] = json!(code);
        }
        assert_eq!(
            project(&source, &fixture["context"])?,
            expected,
            "boundary {code}"
        );
        cases += 1;
    }
    for (code, target) in [(0, None), (4, Some("ipv4")), (6, Some("ipv6")), (99, None)] {
        let mut source = fixture["source"].clone();
        let mut expected = fixture["expected"].clone();
        source["connection_info"]["protocol_ver_id"] = json!(code);
        let label = if code == 99 {
            json!("producer version")
        } else {
            reference["objects"]["network_connection_info"]["attributes"]["protocol_ver_id"]["enum"]
                [code.to_string()]["caption"]
                .clone()
        };
        source["connection_info"]["protocol_ver"] = label.clone();
        let o = &mut expected["ecspect"]["target"]["connection_observation"][0];
        o["protocol_version_label"] = label;
        if let Some(value) = target {
            expected["network"]["type"] = json!(value);
        } else {
            o.as_object_mut()
                .ok_or_else(|| invalid("observation"))?
                .remove("protocol_version_ref");
            o["protocol_version_unmapped_code"] = json!(code);
            expected["network"]
                .as_object_mut()
                .ok_or_else(|| invalid("network"))?
                .remove("type");
        }
        assert_eq!(
            project(&source, &fixture["context"])?,
            expected,
            "version {code}"
        );
        cases += 1;
    }
    for (removed, kept, reference_leaf) in [("uuid", "uid", "uid_ref"), ("uid", "uuid", "uuid_ref")]
    {
        let mut source = fixture["source"].clone();
        let mut expected = fixture["expected"].clone();
        source["connection_info"]["session"]
            .as_object_mut()
            .ok_or_else(|| invalid("session"))?
            .remove(removed);
        expected["entity"]["target"][2]["id"] = source["connection_info"]["session"][kept].clone();
        let session = &mut expected["ecspect"]["target"]["connection_observation"][0]["session"];
        session[reference_leaf] = json!("/entity/target/2/id");
        session
            .as_object_mut()
            .ok_or_else(|| invalid("session"))?
            .remove(&format!("{removed}_ref"));
        assert_eq!(
            project(&source, &fixture["context"])?,
            expected,
            "single session ID {kept}"
        );
        cases += 1;
    }
    let mut source = fixture["source"].clone();
    let mut expected = fixture["expected"].clone();
    source["connection_info"]["session"]["uid"] =
        source["connection_info"]["session"]["uuid"].clone();
    expected["entity"]["target"][2]["id"] = source["connection_info"]["session"]["uid"].clone();
    for field in ["uid_ref", "uuid_ref"] {
        expected["ecspect"]["target"]["connection_observation"][0]["session"][field] =
            json!("/entity/target/2/id");
    }
    assert_eq!(
        project(&source, &fixture["context"])?,
        expected,
        "same value retains both identifier roles without duplicated storage"
    );
    cases += 1;
    for (source_member, target_member) in [
        ("created_time", "created_time_millis"),
        ("created_time_dt", "created_time_dt"),
        ("is_mfa", "mfa_used"),
        ("uid_alt", "uid_alt_ref"),
    ] {
        let mut source = fixture["source"].clone();
        let mut expected = fixture["expected"].clone();
        source["connection_info"]["session"]
            .as_object_mut()
            .ok_or_else(|| invalid("session"))?
            .remove(source_member);
        expected["ecspect"]["target"]["connection_observation"][0]["session"]
            .as_object_mut()
            .ok_or_else(|| invalid("session"))?
            .remove(target_member);
        if source_member == "uid_alt" {
            expected["entity"]["target"][2]
                .as_object_mut()
                .ok_or_else(|| invalid("entity"))?
                .remove("raw");
        }
        assert_eq!(
            project(&source, &fixture["context"])?,
            expected,
            "absent optional {source_member}"
        );
        cases += 1;
    }
    let mut context = fixture["context"].clone();
    context["entity"]["target"] = context["entity"]["target"][0].clone();
    assert_eq!(
        project(&fixture["source"], &context)?,
        fixture["expected"],
        "scalar entity pool wrapping"
    );
    cases += 1;
    let mut source = fixture["source"].clone();
    let mut expected = fixture["expected"].clone();
    source["connection_info"]
        .as_object_mut()
        .ok_or_else(|| invalid("connection"))?
        .remove("session");
    expected["entity"]["target"]
        .as_array_mut()
        .ok_or_else(|| invalid("entities"))?
        .pop();
    expected["ecspect"]["target"]["connection_observation"][0]
        .as_object_mut()
        .ok_or_else(|| invalid("observation"))?
        .remove("session");
    assert_eq!(
        project(&source, &fixture["context"])?,
        expected,
        "absent session is not fabricated"
    );
    cases += 1;
    let mut source = fixture["source"].clone();
    let mut expected = fixture["expected"].clone();
    source["connection_info"]["session"] = json!({});
    expected["entity"]["target"][2] =
        json!({"type":["session"],"ecspect":{"context":{"role":"session"}}});
    expected["ecspect"]["target"]["connection_observation"][0]["session"] =
        json!({"binding":"target_session","session_ref":"/entity/target/2"});
    assert_eq!(
        project(&source, &fixture["context"])?,
        expected,
        "explicit empty session occurrence is preserved"
    );
    cases += 1;
    let mut source = fixture["source"].clone();
    let mut expected = fixture["expected"].clone();
    source["connection_info"]
        .as_object_mut()
        .ok_or_else(|| invalid("connection"))?
        .remove("uid");
    expected["entity"]["target"]
        .as_array_mut()
        .ok_or_else(|| invalid("entities"))?
        .remove(1);
    let o = &mut expected["ecspect"]["target"]["connection_observation"][0];
    o.as_object_mut()
        .ok_or_else(|| invalid("observation"))?
        .remove("uid_ref");
    o.as_object_mut()
        .ok_or_else(|| invalid("observation"))?
        .remove("connection_owner_ref");
    for field in [
        "session_ref",
        "uid_ref",
        "uuid_ref",
        "uid_alt_ref",
        "credential_uid_ref",
    ] {
        let value = o["session"][field]
            .as_str()
            .ok_or_else(|| invalid("reference"))?
            .replace("/entity/target/2", "/entity/target/1");
        o["session"][field] = json!(value);
    }
    assert_eq!(
        project(&source, &fixture["context"])?,
        expected,
        "absent connection UID creates no fabricated identity"
    );
    cases += 1;
    for field in [
        "transport",
        "type",
        "community_id",
        "iana_number",
        "direction",
    ] {
        let mut context = fixture["context"].clone();
        context["network"][field] = json!(if field == "type" {
            "ipv6"
        } else if field == "direction" {
            "internal"
        } else {
            "conflicting"
        });
        assert!(
            project(&fixture["source"], &context).is_err(),
            "accepted carrier conflict {field}"
        );
    }
    let mut source = fixture["source"].clone();
    source["connection_info"]["session"]["unexpected"] = json!(1);
    let error = project(&source, &fixture["context"])
        .err()
        .ok_or_else(|| invalid("unknown source field refused"))?;
    assert!(
        error
            .to_string()
            .contains("/connection_info/session/unexpected"),
        "source detail lost: {error}"
    );
    let mut source = fixture["source"].clone();
    source["activity_id"] = json!(2);
    assert!(
        project(&source, &fixture["context"]).is_err(),
        "wrong source activity accepted"
    );
    let mut source = fixture["source"].clone();
    source["connection_info"]["session"]["uuid"] = json!("not-a-uuid");
    assert!(
        project(&source, &fixture["context"]).is_err(),
        "invalid UUID accepted"
    );
    println!("writer branches: {cases} independent expected outputs; eight additional refusals");
    Ok(())
}
