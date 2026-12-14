use super::*;
#[test]
fn linked_integer_export_keeps_nested_owner_width_and_overflow_refusal() -> Result<(), Error> {
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/whois/as-declaration.json"
    ))?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/whois/as-reference.json"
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
    let branch = rows
        .iter()
        .find(|r| r.role == "record_linked_integer")
        .ok_or_else(|| invalid("missing linked integer export branch"))?;
    assert_eq!(branch.field, "osint.whois.autonomous_system.number");
    assert_eq!(branch.target, "entity.target.ecspect.whois.as.number");
    assert_eq!(branch.predicate["target_encoding"], "signed_i64");
    assert_eq!(
        branch.predicate["transformation"],
        "exact_integer_to_signed_decimal"
    );
    assert_eq!(branch.predicate["minimum"], i64::MIN);
    assert_eq!(branch.predicate["maximum"], i64::MAX);
    assert_eq!(branch.predicate["overflow"], "refused");
    let mut info = json!({});
    metadata(branch, &reference, &mut info)?;
    assert_eq!(
        info["member_source_owners"][0]["object"],
        "autonomous_system"
    );
    assert_eq!(
        info["member_source_owners"][0]["constraints"]["at_least_one"],
        json!(["number", "name"])
    );
    assert_eq!(info["linked_ancestry"][0]["scope"]["value"], "whois");
    assert!(
        rows.iter()
            .any(|r| r.field == "osint.whois.autonomous_system.name"
                && r.target == "entity.target.ecspect.whois.as.organization.name")
    );
    Ok(())
}
