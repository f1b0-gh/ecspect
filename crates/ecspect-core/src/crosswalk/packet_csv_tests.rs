//! Root append semantics must not depend on an optional identity or discriminator.
use super::*;
use crate::conversion::FreshRecordGroup;

fn packet_group() -> Result<FreshRecordGroup, Error> {
    Ok(serde_json::from_value(json!({
        "id":"packet_list", "meaning":"Preserve captured packets without inventing identities or links.",
        "records":{"source_path":["packet_list"],"source_object":"packet", "target_collection":"event.ecspect.packet",
            "fields":[{"source":"value","target":"payload"}],
            "integers":[{"source":"sequence_number","target":"sequence_number"}],"enumerations":[],"linked_records":[]}
    }))?)
}

#[test]
fn identity_free_fresh_roots_export_append_without_an_invented_link() -> Result<(), Error> {
    let group = packet_group()?;
    let rows = fresh_record_export::branches(&group)?;
    assert_eq!(rows.len(), 3);
    for row in rows {
        let attr = if row.role == "record_fresh_root" {
            json!({"is_array":true,"requirement":"optional","type":"object_t"})
        } else {
            json!({"requirement":"optional","caption":"Packet member"})
        };
        let info = fresh_record_export::metadata(&group, &row, &attr, &json!({}))?;
        assert_eq!(info["missing_target"], "append_new_root", "{}", row.role);
        assert_eq!(info["source_absent_existing_target"], "preserved");
        assert!(info.get("linked_record").is_none(), "{}", row.role);
        assert!(info.get("root_reference").is_none());
        assert_eq!(
            info["fresh_root"]["existing_scalar_pool"],
            "wrap_object_when_appending_and_native_relations_remain_valid"
        );
    }
    Ok(())
}

#[test]
fn fresh_root_does_not_advertise_an_undeclared_uid_copy() -> Result<(), Error> {
    let group = packet_group()?;
    let rows = fresh_record_export::branches(&group)?;
    let root = rows
        .iter()
        .find(|r| r.role == "record_fresh_root")
        .ok_or_else(|| invalid("missing root"))?;
    assert!(root.predicate.get("optional_uid").is_none());
    let declared = FreshRecordGroup {
        id: "osint".into(),
        meaning: "Preserve the explicitly declared optional OSINT UID".into(),
        records: serde_json::from_slice(include_bytes!(
            "../../../../fixtures/conversion/whois/fresh-declaration.json"
        ))?,
    };
    let rows = fresh_record_export::branches(&declared)?;
    let root = rows
        .iter()
        .find(|r| r.role == "record_fresh_root")
        .ok_or_else(|| invalid("missing root"))?;
    assert_eq!(root.predicate["optional_uid"], "copied_only_if_present");
    Ok(())
}
