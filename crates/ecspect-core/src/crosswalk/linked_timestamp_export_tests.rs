use super::*;

#[test]
fn native_date_pair_exports_both_sources_to_one_date() -> Result<(), Error> {
    let records: Vec<AnchoredLinkedRecord> = serde_json::from_value(json!([{
        "source":"programmatic_credentials","source_record":"programmatic_credential",
        "source_array":true,"target_collection":"entity.target",
        "scope":["ecspect.context.role","credential"],"binding":"credential_link",
        "owner_endpoint":"user_ref","target_endpoint":"credential_ref","fields":[],
        "date_pairs":[{
            "source_millis":"last_used_time","source_datetime":"last_used_time_dt",
            "target":"lifecycle.last_activity"
        }]
    }]))?;
    let mut rows = Vec::new();
    branches(
        &records,
        ("user", "assignee"),
        "event.ecspect.user_source_observation",
        &[],
        &mut rows,
    );
    let dates: Vec<_> = rows
        .iter()
        .filter(|row| row.role == "record_linked_native_date_pair")
        .collect();
    assert_eq!(dates.len(), 2);
    for (row, (leaf, encoding)) in dates.into_iter().zip([
        ("last_used_time", "epoch_millis"),
        ("last_used_time_dt", "datetime_text"),
    ]) {
        assert_eq!(
            row.field,
            format!("assignee.programmatic_credentials.{leaf}")
        );
        assert_eq!(row.target, "entity.target.lifecycle.last_activity");
        assert_eq!(row.predicate["source_encoding"], encoding);
        assert_eq!(
            row.predicate["target_encoding"],
            "native_date_scalar_or_pair"
        );
        assert_eq!(row.predicate["missing_partner"], "not_synthesized");
    }
    Ok(())
}
#[test]
fn linked_time_export_keeps_both_original_forms_units_and_agreement() -> Result<(), Error> {
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/whois/timestamps-declaration.json"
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
    let dates: Vec<_> = rows
        .iter()
        .filter(|r| r.role == "record_linked_timestamp")
        .collect();
    assert_eq!(dates.len(), 4);
    for (source, target) in [
        ("created_time", "created_at"),
        ("last_seen_time", "last_updated_or_seen_at"),
    ] {
        for (suffix, target_suffix, encoding) in
            [("", "", "signed_i64"), ("_dt", "_datetime", "scalar_text")]
        {
            let branch = dates
                .iter()
                .find(|b| b.field == format!("osint.whois.{source}{suffix}"))
                .ok_or_else(|| invalid("timestamp export branch missing"))?;
            assert_eq!(
                branch.target,
                format!("entity.target.ecspect.whois.{target}{target_suffix}")
            );
            assert_eq!(branch.predicate["target_encoding"], encoding);
            assert_eq!(branch.predicate["epoch_unit"], "milliseconds");
            assert_eq!(
                branch.predicate["datetime_output"],
                "original_text_with_offset"
            );
            assert_eq!(
                branch.predicate["agreement"],
                "same_exact_instant_when_both_present"
            );
            assert_eq!(branch.predicate["missing_partner"], "not_synthesized");
            assert_eq!(
                branch.predicate["source_encoding"]["epoch_field"],
                format!("osint.whois.{source}")
            );
            assert_eq!(
                branch.predicate["source_encoding"]["datetime_field"],
                format!("osint.whois.{source}_dt")
            );
            let mut info = json!({});
            metadata(branch, &reference, &mut info)?;
            assert_eq!(info["linked_ancestry"][0]["scope"]["value"], "whois");
        }
    }
    Ok(())
}
