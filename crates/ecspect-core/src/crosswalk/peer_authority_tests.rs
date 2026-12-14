use super::*;
use crate::{compatibility::Compatibility, conversion::PeerRecordGroup, model::Definition};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn registered_peer_placements_have_typed_authority_on_both_sides() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let owner = catalogue
        .entry(peer_export::DETAIL_OWNER)
        .ok_or_else(|| invalid("missing peer owner"))?;
    let Definition::ExtensionObject(object) = catalogue.typed_definition(&owner.id)? else {
        return Err(invalid("wrong peer owner kind"));
    };
    let module = owner
        .module
        .to_str()
        .ok_or_else(|| invalid("invalid module"))?;
    let mut authorities = BTreeMap::new();
    insert_record_field_authorities(&mut authorities, &object, module, &Compatibility::load()?)?;
    let group = PeerRecordGroup {
        id: "peer_endpoints".into(),
        fields: vec!["src_endpoint".into(), "dst_endpoint".into()],
        meaning: "Registered peer endpoint detail export".into(),
        reported_details: true,
    };
    let containers = peer_export::detail_containers(&group, &authorities, module)?;
    assert_eq!(containers.len(), 32);
    let expression = crate::import(
        &root.join("catalogue/library/network-file-reported-endpoint-details.ncl"),
        "ncl",
    )?;
    let fields = crate::evaluate_expression(&format!(
        "(({expression}).extend_object {{fields=[]}}).fields"
    ))?;
    let declared: Vec<crate::model::definitions::FieldDef> = serde_json::from_value(fields)?;
    let source = crate::evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
    assert_eq!(declared.len(), 348);
    for field in declared {
        if field.kind == "object" {
            assert_eq!(containers.get(&field.path), Some(&module));
        } else {
            assert_eq!(authorities[&field.path].kind, field.kind);
        }
    }
    let branches = peer_export::branches(&group);
    for branch in branches
        .iter()
        .filter(|b| containers.contains_key(&b.target))
    {
        let selection = format!("class:network_file_activity.{}", branch.field);
        let resolved = resolve_source(&source, &selection).map_err(invalid)?;
        let actual = peer_export::object_authority(
            &branch.target,
            resolved_attribute(&source, &resolved)?,
            module,
        )?;
        assert_eq!(
            actual,
            ("object".into(), vec![module.to_owned()]),
            "{selection}"
        );
    }
    for role in ["source", "destination"] {
        let targets = branches
            .iter()
            .filter(|b| b.role == "reported_endpoint_detail" && b.predicate["native_scope"] == role)
            .map(|b| b.target.as_str())
            .collect::<BTreeSet<_>>();
        assert_eq!(targets.len(), 348);
        for target in targets {
            if containers.contains_key(target) {
                assert!(!authorities.contains_key(target));
            } else {
                assert_eq!(
                    authorities[target].definitions,
                    BTreeSet::from([module.to_owned()])
                );
            }
        }
    }
    let pool = "ecspect.target.endpoint_observation.reported_details.pool";
    for malformed in [json!({"type":"string_t"}), json!({})] {
        assert!(peer_export::object_authority(pool, &malformed, module).is_err());
    }
    assert!(containers.contains_key(pool));
    assert!(!containers.contains_key(&format!("{pool}.uid")));
    let key = format!("{pool}.uid");
    let mut leaf = authorities
        .remove(&key)
        .ok_or_else(|| invalid("missing test leaf"))?;
    assert!(peer_export::detail_containers(&group, &authorities, module).is_err());
    leaf.definitions
        .insert("objects/extensions/foreign/main.ncl".into());
    authorities.insert(key.clone(), leaf);
    assert!(peer_export::detail_containers(&group, &authorities, module).is_err());
    let leaf = authorities
        .get_mut(&key)
        .ok_or_else(|| invalid("missing test leaf"))?;
    leaf.definitions = BTreeSet::from([module.to_owned()]);
    authorities.insert(
        pool.into(),
        RecordFieldAuthority {
            kind: "keyword".into(),
            ecs_reuse: None,
            definitions: BTreeSet::from([module.to_owned()]),
        },
    );
    assert!(peer_export::detail_containers(&group, &authorities, module).is_err());
    Ok(())
}
