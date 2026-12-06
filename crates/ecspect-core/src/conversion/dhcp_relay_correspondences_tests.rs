use super::branches;
use crate::{Error, crosswalk::resolve_source};
use serde_json::Value;
use std::collections::BTreeSet;

#[test]
fn all_relay_branches_resolve_without_confusing_the_relay_and_network_peers() -> Result<(), Error> {
    let rule: Value = serde_json::from_str(include_str!(env!("ECSPECT_TEST_DHCP_RELAY_CSV_RULE")))?;
    let reference: Value =
        serde_json::from_str(include_str!(env!("ECSPECT_TEST_DHCP_RELAY_CSV_REFERENCE")))?;
    let rows = branches(&rule["fresh_records"]["records"]["reported_dhcp_relay"])?;
    assert_eq!(rows.len(), 19);
    let mut keys = BTreeSet::new();
    let mut canonical = BTreeSet::new();
    for row in rows {
        let resolved = resolve_source(&reference, &format!("class:dhcp_activity.{}", row.field))
            .map_err(Error::Invalid)?;
        assert!(keys.insert((row.field.clone(), row.target.clone())));
        canonical.insert(
            resolved["canonical"]
                .as_str()
                .ok_or_else(|| Error::Invalid("Missing canonical DHCP source".into()))?
                .to_owned(),
        );
        assert_eq!(row.predicate["owner"], "reported_dhcp_relay");
        assert!(!row.target.starts_with("source.") && !row.target.starts_with("destination."));
        if row.field == "relay.ip" {
            assert_eq!(row.target, "related.ip");
            assert_eq!(
                row.predicate["binding"]["native_binding"],
                "source_network_interface_ip"
            );
        }
        if row.target.ends_with(".reported_type") {
            assert_eq!(row.field, "relay.type");
            assert_eq!(
                row.predicate["when"],
                "known_type_code_and_reported_label_differs"
            );
        }
    }
    assert_eq!(canonical.len(), 15);
    assert!(canonical.contains("classes.dhcp_activity.attributes.relay"));
    assert!(canonical.contains("objects.port_info.attributes.port"));
    assert!(canonical.contains("objects.network_interface.attributes.uid_numeric"));
    Ok(())
}
