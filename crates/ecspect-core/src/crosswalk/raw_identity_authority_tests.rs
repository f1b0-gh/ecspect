use super::*;

#[test]
fn registered_web_resource_uids_keep_separate_native_leaf_and_ecs_carrier_authorities()
-> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let inputs = crate::snapshot::capture(&root)?;
    let ecs = crate::ecs::EcsReference::load()?;
    let authorities = BTreeMap::new();
    for class in ["web_resources_activity", "web_resource_access_activity"] {
        let file = format!("correspondences/native/{class}_reported_web_resource_original.ncl");
        let rule = crate::evaluate(&root.join(file), None)?;
        let group = serde_json::from_value(rule["fresh_records"].clone())?;
        let mut branches = fresh_record_export::branches(&group)?;
        for (field, kind, evidence) in [
            ("uid", "keyword", "compiled_native_raw_keyword"),
            ("uid_alt", "keyword", "compiled_native_raw_keyword"),
            ("uid_numeric", "long", "compiled_native_raw_long"),
        ] {
            let branch = branches
                .iter()
                .find(|row| row.field == format!("web_resources.{field}"))
                .ok_or_else(|| invalid("registered web resource member missing"))?;
            assert_eq!(branch.target, format!("entity.target.raw.{field}"));
            let (ty, definitions, proof) = member_authority(branch, &authorities, &ecs, &inputs)?;
            assert_eq!(ty, kind);
            assert!(definitions.is_empty());
            let proof = proof.ok_or_else(|| invalid("missing raw member provenance"))?;
            assert_eq!(proof["kind"], evidence);
            assert_eq!(proof["leaf"], branch.target);
            assert_eq!(proof["ecs_carrier"]["field"], "entity.target.raw");
            assert_eq!(
                proof["ecs_carrier"]["reference_sha256"],
                inputs.files["reference/ecs/9.5.0.ncl"]
            );
        }
        let uid = branches
            .iter_mut()
            .find(|row| row.field == "web_resources.uid")
            .ok_or_else(|| invalid("registered web resource UID missing"))?;
        let mut wrong_ecs = crate::ecs::EcsReference::load()?;
        wrong_ecs
            .fields
            .get_mut("entity.target.raw")
            .ok_or_else(|| invalid("missing reference carrier"))?
            .kind = "keyword".into();
        assert!(member_authority(uid, &authorities, &wrong_ecs, &inputs).is_err());
        wrong_ecs.fields.remove("entity.target.raw");
        assert!(member_authority(uid, &authorities, &wrong_ecs, &inputs).is_err());
        uid.role = "record_fresh_member";
        assert!(member_authority(uid, &authorities, &ecs, &inputs).is_err());
        uid.role = "record_fresh_identity";
        uid.target = "entity.target.raw.unknown".into();
        assert!(member_authority(uid, &authorities, &ecs, &inputs).is_err());
    }
    Ok(())
}
