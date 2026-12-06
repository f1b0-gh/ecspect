use super::{branches, descriptions};
use crate::{Error, crosswalk::resolve_source};
use serde_json::Value;
use std::collections::BTreeSet;

#[test]
fn rows_resolve_the_two_native_owners_and_keep_distinct_numeric_branches() -> Result<(), Error> {
    let rule: Value = serde_json::from_str(include_str!(env!("ECSPECT_TEST_SMB_RPC_RULE")))?;
    let source: Value = serde_json::from_str(include_str!(env!("ECSPECT_TEST_SMB_RPC_REFERENCE")))?;
    let rows = branches(&rule["fresh_records"]["records"]["reported_smb_dce_rpc"])?;
    assert_eq!(rows.len(), 13);
    let descriptions = descriptions(
        &rule["fresh_records"]["records"]["reported_smb_dce_rpc"],
        &source,
    )?;
    assert_eq!(descriptions.len(), 10);
    assert!(descriptions["dce_rpc.rpc_interface"].contains("remote procedure call"));
    let mut keys = BTreeSet::new();
    for row in &rows {
        let definition = resolve_source(&source, &format!("class:smb_activity.{}", row.field))
            .map_err(Error::Invalid)?;
        assert!(keys.insert((definition["canonical"].to_string(), &row.target)));
        let arrays = if row.field == "dce_rpc.flags" {
            serde_json::json!(["dce_rpc.flags"])
        } else {
            serde_json::json!([])
        };
        assert_eq!(definition["arrays"], arrays);
        assert_eq!(
            row.predicate["ownership"],
            "same_reported_smb_dce_rpc_occurrence"
        );
        if row.field.starts_with("dce_rpc.rpc_interface") {
            assert!(row.target.starts_with("event.ecspect.dce_rpc.interface"));
        }
    }
    for (field, prefix) in [
        ("dce_rpc.opnum", "event.ecspect.dce_rpc.opnum"),
        (
            "dce_rpc.rpc_interface.ack_reason",
            "event.ecspect.dce_rpc.interface.ack_reason",
        ),
        (
            "dce_rpc.rpc_interface.ack_result",
            "event.ecspect.dce_rpc.interface.ack_result",
        ),
    ] {
        let pair: BTreeSet<_> = rows
            .iter()
            .filter(|row| row.field == field)
            .map(|row| (row.target.clone(), row.predicate["encoding"].as_str()))
            .collect();
        assert_eq!(
            pair,
            BTreeSet::from([
                (prefix.into(), Some("exact_signed_long")),
                (
                    format!("{prefix}_decimal"),
                    Some("exact_decimal_outside_signed_long")
                ),
            ])
        );
    }
    let flags = rows
        .iter()
        .find(|row| row.field == "dce_rpc.flags")
        .ok_or_else(|| Error::Invalid("Missing SMB flags correspondence".into()))?;
    assert_eq!(flags.predicate["encoding"], "ordered_text_array");
    assert_eq!(flags.predicate["duplicates"], "preserved");
    Ok(())
}
