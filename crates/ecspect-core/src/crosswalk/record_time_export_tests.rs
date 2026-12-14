use super::*;
#[test]
fn owned_temporal_metadata_preserves_pair_agreement_and_distinct_outputs() -> Result<(), Error> {
    let pair: RecordTimestamp = serde_json::from_value(
        json!({"source_field":"created_time","source_datetime_field":"created_time_dt",
        "target_millis":"created_time_millis","target_datetime":"created_time_dt"}),
    )?;
    for index in [0, 1] {
        let value = owned_projection_metadata(OwnedProjection::Timestamp(&pair, index), "notes");
        assert_eq!(
            value["source_encoding"],
            json!({"kind":"paired_timestamp_millis","epoch_field":"notes.created_time","datetime_field":"notes.created_time_dt"})
        );
        assert_eq!(
            value["target_encoding"],
            if index == 0 {
                "signed_i64"
            } else {
                "scalar_text"
            }
        );
        assert_eq!(value["output"], "copy_only_supplied_representations");
        assert_eq!(value["agreement"], "same_exact_instant_when_both_present");
        assert_eq!(value["missing_partner"], "not_synthesized");
        assert_eq!(value["submillisecond_precision"], "refused_unless_zero");
        assert_eq!(value["calendar_range"], "UTC years 0001 through 9999");
    }
    let field: RecordField =
        serde_json::from_value(json!({"source":"comment","target":"comment"}))?;
    assert_eq!(
        owned_projection_metadata(OwnedProjection::Text(&field), "notes"),
        json!({"source_encoding":{"kind":"text"},"target_encoding":"scalar_text","empty_collection":null})
    );
    Ok(())
}
