use super::*;
use crate::{compatibility::Compatibility, model::definitions::ObjectDef, snapshot::Snapshot};
use std::collections::BTreeMap;
const TARGET: &str = "entity.target.ecspect.whois.as.number";
const SOURCE: &str = "threat.indicator.as.number";
fn object() -> Result<ObjectDef, Error> {
    Ok(serde_json::from_value(
        json!({"name":"whois_metadata","instantiated_as":"whois","roles":["target"],
        "fields":[{"path":TARGET,"type":"long","ecs_reuse":SOURCE}]}),
    )?)
}
#[test]
fn reuse_export_retains_exact_extension_origin_and_rejects_forged_context() -> Result<(), Error> {
    let guard = Compatibility::load()?;
    let ecs = crate::ecs::EcsReference::load()?;
    let mut authorities = BTreeMap::new();
    insert_record_field_authorities(&mut authorities, &object()?, "objects/whois.ncl", &guard)?;
    let inputs = Snapshot {
        sha256: "synthetic unit input".into(),
        bytes: 0,
        files: BTreeMap::from([("reference/ecs/9.5.0.ncl".into(), "a".repeat(64))]),
    };
    let row = json!({"target":TARGET,"target_type":"long","target_context":{"role":"record_linked_field"}});
    let mut rows = vec![
        row.clone(),
        json!({"target":"process.pid","target_type":"long","target_context":{}}),
    ];
    attach_reuse_provenance(&mut rows, &authorities, &ecs, &inputs)?;
    let origin = &rows[0]["target_context"]["ecs_reuse"];
    assert_eq!(origin["placement"], "ecspect_extension");
    assert_eq!(origin["target"], TARGET);
    assert_eq!(origin["source"]["field"], SOURCE);
    assert_eq!(origin["source"]["type"], "long");
    assert_eq!(origin["source"]["version"], "9.5.0");
    assert_eq!(origin["source"]["source_sha256"], ecs.source_sha256());
    assert_eq!(origin["source"]["reference_sha256"], "a".repeat(64));
    assert!(rows[0]["target_context"].get("ecs_reference").is_none());
    assert!(rows[1]["target_context"].get("ecs_reuse").is_none());
    let once = rows.clone();
    attach_reuse_provenance(&mut rows, &authorities, &ecs, &inputs)?;
    assert_eq!(rows, once);
    for pointer in [
        "/target_context/ecs_reuse/placement",
        "/target_context/ecs_reuse/source/field",
        "/target_type",
    ] {
        let mut bad = rows.clone();
        *bad[0]
            .pointer_mut(pointer)
            .ok_or_else(|| invalid("fixture pointer"))? = json!("forged");
        assert!(attach_reuse_provenance(&mut bad, &authorities, &ecs, &inputs).is_err());
    }
    let mut native_claim = vec![row.clone()];
    native_claim[0]["target_context"]["ecs_reference"] = json!({"field":TARGET});
    assert!(attach_reuse_provenance(&mut native_claim, &authorities, &ecs, &inputs).is_err());
    assert!(
        attach_reuse_provenance(
            &mut [row],
            &authorities,
            &ecs,
            &Snapshot {
                sha256: String::new(),
                bytes: 0,
                files: BTreeMap::new()
            }
        )
        .is_err()
    );
    let mut missing = object()?;
    missing.fields[0].ecs_reuse = None;
    assert!(
        insert_record_field_authorities(&mut authorities, &missing, "objects/missing.ncl", &guard)
            .is_err()
    );
    let mut wrong = object()?;
    wrong.fields[0].ecs_reuse = Some("source.as.number".into());
    assert!(
        insert_record_field_authorities(&mut authorities, &wrong, "objects/wrong.ncl", &guard)
            .is_err()
    );
    Ok(())
}
