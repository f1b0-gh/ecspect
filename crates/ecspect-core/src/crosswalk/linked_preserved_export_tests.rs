use super::*;
#[test]
fn retained_source_codes_are_exported_without_claiming_a_native_mapping() -> Result<(), Error> {
    let mut declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/whois/geo-declaration.json"
    ))?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/whois/geo-reference.json"
    ))?;
    // Source code 1 is valid, but this authored rule deliberately makes no native claim.
    let enumeration = &mut declaration["linked_records"][0]["enumerations"][0];
    enumeration["known_values"] = json!([{"source_id":2,"target_value":"unsigned"}]);
    enumeration["preserved_codes"] = json!([1]);
    let records: Vec<AnchoredLinkedRecord> =
        serde_json::from_value(declaration["linked_records"].clone())?;
    let mut rows = Vec::new();
    branches(
        &records,
        ("osint", "osint"),
        "threat.indicator",
        &[],
        &mut rows,
    );
    let retained = rows
        .iter()
        .find(|r| {
            r.role == "record_linked_enum_unmapped" && r.field == "osint.whois.dnssec_status_id"
        })
        .ok_or_else(|| invalid("missing retained source codes"))?;
    assert_eq!(retained.predicate["in"], json!([0, 99, 1]));
    assert_eq!(
        retained.target,
        "entity.target.ecspect.whois.dnssec_status_unmapped_code"
    );
    assert_eq!(retained.predicate["transformation"], "retain_unmapped_code");
    let known = rows
        .iter()
        .find(|r| r.role == "record_linked_enum_known" && r.field == retained.field)
        .ok_or_else(|| invalid("missing known enum branch"))?;
    assert_eq!(known.predicate["in"], json!([2]));
    let mut info = json!({});
    metadata(retained, &reference, &mut info)?;
    assert_eq!(info["linked_ancestry"][0]["source_record"], "whois");
    Ok(())
}

#[test]
fn linked_enum_specialization_exports_its_own_exclusive_branch() -> Result<(), Error> {
    let rules: Vec<crate::conversion::AnchoredLinkedEnumeration> =
        serde_json::from_value(json!([{
            "source":"type_id","source_label":"type","target":"type",
            "target_label":"ecspect.kind.label","target_unmapped":"ecspect.kind.unmapped_code",
            "known_values":[{"source_id":1,"target_value":"file"}],
            "native_detail":{"target_path":"ecspect.kind.specialization","primary_value":"file",
                "known_values":[{"source_id":8,"target_value":"executable"}]},
            "label_policy":"preserve_reported"
        }]))?;
    let mut rows = Vec::new();
    enumeration_branches(&rules, "file", "file", &mut rows);
    assert_eq!(rows.len(), 4);
    for (row, target, ids) in [
        (&rows[0], "file.type", json!([1, 8])),
        (&rows[1], "file.ecspect.kind.specialization", json!([8])),
        (&rows[2], "file.ecspect.kind.unmapped_code", json!([0, 99])),
    ] {
        assert_eq!(row.field, "file.type_id");
        assert_eq!(row.target, target);
        assert_eq!(row.predicate["in"], ids);
        assert_eq!(row.predicate["label_policy"], "preserve_reported");
    }
    assert_eq!(rows[3].field, "file.type");
    assert_eq!(rows[3].target, "file.ecspect.kind.label");
    Ok(())
}
