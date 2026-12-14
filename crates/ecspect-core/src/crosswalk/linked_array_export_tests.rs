use super::*;
fn fixture() -> Result<(Vec<RecordProjectionBranch>, Value), Error> {
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/whois/contacts-declaration.json"
    ))?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/whois/contacts-reference.json"
    ))?;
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
    Ok((rows, reference))
}
#[test]
fn array_export_exposes_occurrence_evidence_and_boolean_presence() -> Result<(), Error> {
    let (rows, reference) = fixture()?;
    let array = rows
        .iter()
        .find(|r| r.role == "record_linked_object" && r.field == "osint.whois.domain_contacts")
        .ok_or_else(|| invalid("array branch missing"))?;
    assert_eq!(
        array.predicate["linked_ancestry"][1]["source_form"],
        "array"
    );
    assert_eq!(array.predicate["source_encoding"], "ordered_object_array");
    let mut context = json!({});
    metadata(array, &reference, &mut context)?;
    assert_eq!(
        context["linked_record"]["occurrence"],
        "one_record_per_array_occurrence"
    );
    assert_eq!(
        context["linked_record"]["shared_original_target"],
        "refused"
    );
    assert_eq!(
        context["linked_record"]["replay"],
        "explicit_original_row_association_bound_to_source_and_context"
    );
    let flag = rows
        .iter()
        .find(|r| r.role == "record_linked_presence_constant")
        .ok_or_else(|| invalid("presence branch missing"))?;
    assert_eq!(flag.predicate["target_encoding"], "boolean");
    assert_eq!(flag.predicate["constant"], true);
    Ok(())
}
#[test]
fn linked_enum_export_keeps_known_fallback_label_and_source_vocabulary() -> Result<(), Error> {
    let (rows, reference) = fixture()?;
    for (role, field, target) in [
        ("record_linked_enum_known", "type_id", "sub_type"),
        (
            "record_linked_enum_unmapped",
            "type_id",
            "ecspect.domain_contact.unmapped_type_code",
        ),
        (
            "record_linked_enum_label",
            "type",
            "ecspect.domain_contact.type_label",
        ),
    ] {
        let row = rows
            .iter()
            .find(|r| r.role == role && r.field == format!("osint.whois.domain_contacts.{field}"))
            .ok_or_else(|| invalid(format!("enum branch missing {role}")))?;
        assert_eq!(row.target, format!("entity.target.{target}"));
        let mut context = json!({});
        metadata(row, &reference, &mut context)?;
        assert_eq!(
            context["source_enum"],
            reference["objects"]["domain_contact"]["attributes"]["type_id"]["enum"]
        );
        if role == "record_linked_enum_known" {
            assert_eq!(row.predicate["in"], json!([1, 2, 3, 4, 5]));
        }
        if role == "record_linked_enum_unmapped" {
            assert_eq!(row.predicate["in"], json!([0, 99]));
            assert_eq!(row.predicate["require_other_label"], true);
        }
    }
    Ok(())
}
