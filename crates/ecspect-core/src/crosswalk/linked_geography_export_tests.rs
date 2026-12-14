use super::*;
#[test]
fn linked_geographic_export_keeps_owner_partial_axes_and_exact_agreement() -> Result<(), Error> {
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/whois/geo-declaration.json"
    ))?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/whois/geo-reference.json"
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
    let geographic: Vec<_> = rows
        .iter()
        .filter(|r| r.role == "record_linked_geographic")
        .collect();
    if geographic.is_empty() {
        return Err(invalid("missing linked geographic export branch"));
    }
    assert_eq!(geographic.len(), 5);
    for row in &geographic {
        assert!(
            row.field
                .starts_with("osint.whois.domain_contacts.location.")
        );
        assert!(row.target.starts_with("entity.target.ecspect."));
        assert_eq!(
            row.predicate["coordinate_order"],
            json!(["longitude", "latitude"])
        );
        assert_eq!(row.predicate["redundant_coordinates"], "must_agree_exactly");
        assert_eq!(row.predicate["missing_axis"], "never_synthesized");
        assert_eq!(row.predicate["null"], "refused");
        let mut info = json!({});
        metadata(row, &reference, &mut info)?;
        assert_eq!(info["member_source_owners"][0]["object"], "location");
        assert_eq!(
            info["linked_ancestry"][1]["scope"]["value"],
            "domain_contact"
        );
    }
    assert_eq!(
        geographic
            .iter()
            .filter(|r| r.target.ends_with("geo.location"))
            .count(),
        3
    );
    for (axis, source) in [("latitude", "lat"), ("longitude", "long")] {
        let row = geographic
            .iter()
            .find(|r| r.target.ends_with(&format!("partial_coordinates.{axis}")))
            .ok_or_else(|| invalid("partial axis export missing"))?;
        assert!(row.field.ends_with(source));
        assert_eq!(row.predicate["target_encoding"], "exact_number_text");
        assert_eq!(
            row.predicate["when"],
            "only_this_axis_without_legacy_coordinates"
        );
    }
    Ok(())
}
