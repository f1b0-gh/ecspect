use super::{branches, descriptions};
use crate::{Error, crosswalk::resolve_source};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[test]
fn sensor_crosswalk_keeps_array_owner_and_both_layer_branches() -> Result<(), Error> {
    let rule: Value = serde_json::from_str(include_str!(env!("ECSPECT_TEST_SENSOR_CSV_RULE")))?;
    let source: Value = serde_json::from_str(include_str!(env!("ECSPECT_TEST_SENSOR_CSV_SOURCE")))?;
    let rows = branches(&rule)?;
    assert_eq!(rows.len(), 7);
    let mut keys = BTreeSet::new();
    for row in &rows {
        let resolved = resolve_source(&source, &format!("class:security_finding.{}", row.field))
            .map_err(Error::Invalid)?;
        assert_eq!(resolved["arrays"], json!(["analytic.sensor_info_list"]));
        let canonical = resolved["canonical"]
            .as_str()
            .ok_or_else(|| Error::Invalid("Missing canonical sensor path".into()))?;
        assert!(keys.insert((canonical.to_owned(), row.target.as_str())));
        assert_eq!(row.predicate["ownership"], "same_analytic_and_sensor_index");
        if row.target.ends_with(".unmapped_layer_code") {
            assert_eq!(row.predicate["codes"], json!([0, 99]));
            assert_eq!(row.predicate["require_label_for"], json!([99]));
        }
        if row.target.ends_with(".layer") {
            assert_eq!(row.predicate["mapping"]["6"], "threat_intel");
        }
        if row.target.ends_with(".reported_uid_numeric") {
            assert_eq!(row.predicate["requires"], "reported_uid");
        }
    }
    assert_eq!(keys.len(), 7);
    let labels = descriptions(&rule, &source)?;
    assert_eq!(labels.len(), 6);
    assert!(
        labels["analytic.sensor_info_list[].sensor_layer_id"].contains("normalized identifier")
    );
    Ok(())
}
