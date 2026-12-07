use super::branches;
use crate::{Error, crosswalk::resolve_source};
use serde_json::Value;
use std::collections::BTreeSet;

#[test]
fn each_owner_exports_one_array_and_four_typed_members() -> Result<(), Error> {
    let rule: Value = serde_json::from_str(include_str!(env!("ECSPECT_TEST_TUNNEL_PORT_RULE")))?;
    let reference: Value =
        serde_json::from_str(include_str!(env!("ECSPECT_TEST_TUNNEL_PORT_REFERENCE")))?;
    let rows = branches(&rule["fresh_records"]["records"]["reported_tunnel_interface_ports"])?;
    assert_eq!(rows.len(), 10);
    for (owner, prefix) in [
        ("inline", "event.ecspect.tunnel.interface"),
        ("typed_reference", "entity.target.ecspect.network_interface"),
    ] {
        let rows: Vec<_> = rows
            .iter()
            .filter(|row| row.predicate["owner"] == owner)
            .collect();
        let mut canonical = BTreeSet::new();
        let mut targets = BTreeSet::new();
        for row in rows {
            let source =
                resolve_source(&reference, &format!("class:tunnel_activity.{}", row.field))
                    .map_err(Error::Invalid)?;
            canonical.insert(
                source["canonical"]
                    .as_str()
                    .ok_or_else(|| Error::Invalid("Missing canonical OCSF source path".into()))?
                    .to_owned(),
            );
            assert!(targets.insert(row.target.as_str()));
            assert_eq!(
                row.predicate["occurrence"],
                "same_reported_interface_and_list_index"
            );
        }
        assert_eq!(
            canonical,
            BTreeSet::from([
                "objects.network_interface.attributes.open_ports".into(),
                "objects.port_info.attributes.port".into(),
                "objects.port_info.attributes.protocol_name".into(),
                "objects.port_info.attributes.protocol_num".into(),
            ])
        );
        let expected = [
            "",
            ".port",
            ".protocol_name",
            ".protocol_num",
            ".protocol_num_decimal",
        ]
        .map(|field| format!("{prefix}.open_ports{field}"));
        assert_eq!(targets, expected.iter().map(String::as_str).collect());
    }
    Ok(())
}
