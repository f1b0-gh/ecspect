//! Receipt integrity: never let an audit silently drop connection projection policy.
use super::*;

fn example() -> (Value, Value, Value) {
    let declaration = json!({"id":"ocsf.example.size","source":{"version":"1.9.0","class":"example","class_uid":1,"nickel_sha256":"source"},"routes":[{"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],"rules":[]});
    let descriptions = json!({});
    let receipt = json!({"identity":{"id":declaration["id"],"catalogue_sha256":"catalogue","rule_sha256":"rule","source":declaration["source"]},"routes":declaration["routes"],"rules":[],"source_descriptions":descriptions});
    (declaration, receipt, descriptions)
}

fn fixture() -> (Value, Value, Value) {
    let (mut declaration, mut receipt, descriptions) = example();
    let group = json!({
        "id":"connection_info",
        "meaning":"Preserve the reported connection and independently owned session",
        "records":{
            "source_path":["connection_info"],
            "target_collection":"ecspect.target.connection_observation",
            "network_path":"network",
            "entity_collection":"entity.target",
            "boundary_values":{"1":"localhost","2":"internal","3":"external"},
            "direction_values":{"1":"inbound","2":"outbound","3":"internal"},
            "protocol_version_values":{"4":"ipv4","6":"ipv6"},
            "bindings":{"network_ref":"finding_connection_network","session.session_ref":"finding_connection_session"}
        }
    });
    declaration["connection_records"] = group.clone();
    receipt["connection_records"] = group;
    (declaration, receipt, descriptions)
}

#[test]
fn connection_receipt_preserves_owners_domains_and_bindings() -> Result<(), Error> {
    let (declaration, receipt, descriptions) = fixture();
    let check = |value: &Value| {
        check_receipt(
            &serde_json::to_vec(value)?,
            &declaration,
            "ocsf.example.size",
            "catalogue",
            "rule",
            &descriptions,
        )
    };
    check(&receipt)?;
    for (pointer, replacement) in [
        ("/connection_records/id", json!("proxy")),
        (
            "/connection_records/meaning",
            json!("Inferred network context"),
        ),
        (
            "/connection_records/records/source_path",
            json!(["proxy_connection_info"]),
        ),
        (
            "/connection_records/records/target_collection",
            json!("entity.target"),
        ),
        ("/connection_records/records/network_path", json!("source")),
        (
            "/connection_records/records/entity_collection",
            json!("entity.actor"),
        ),
        (
            "/connection_records/records/direction_values/3",
            json!("outbound"),
        ),
        (
            "/connection_records/records/protocol_version_values/4",
            json!("ipv6"),
        ),
        (
            "/connection_records/records/boundary_values/1",
            json!("internal"),
        ),
        (
            "/connection_records/records/bindings/network_ref",
            json!("unrelated_owner"),
        ),
        (
            "/connection_records/records/bindings/session.session_ref",
            json!("unrelated_session"),
        ),
        ("/connection_records", Value::Null),
    ] {
        let mut corrupted = receipt.clone();
        *corrupted
            .pointer_mut(pointer)
            .ok_or_else(|| invalid("test pointer absent"))? = replacement;
        assert!(check(&corrupted).is_err(), "accepted changed {pointer}");
    }
    let mut omitted = receipt.clone();
    omitted
        .as_object_mut()
        .ok_or_else(|| invalid("test object absent"))?
        .remove("connection_records");
    assert!(check(&omitted).is_err());
    Ok(())
}

#[test]
fn connection_receipt_rejects_unsolicited_and_null_groups() -> Result<(), Error> {
    let (mut declaration, mut receipt, descriptions) = example();
    receipt["connection_records"] = fixture().1["connection_records"].clone();
    assert!(
        check_receipt(
            &serde_json::to_vec(&receipt)?,
            &declaration,
            "ocsf.example.size",
            "catalogue",
            "rule",
            &descriptions
        )
        .is_err()
    );
    declaration["connection_records"] = Value::Null;
    receipt
        .as_object_mut()
        .ok_or_else(|| invalid("test object absent"))?
        .remove("connection_records");
    assert!(
        check_receipt(
            &serde_json::to_vec(&receipt)?,
            &declaration,
            "ocsf.example.size",
            "catalogue",
            "rule",
            &descriptions
        )
        .is_err()
    );
    Ok(())
}
