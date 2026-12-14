//! A source-owned record can preserve both supplied representations of an instant.
use ecspect_core::{Error, conversion::RecordGroup};
use serde_json::{Value, json};

fn declaration() -> Value {
    json!({"id":"notes","meaning":"Preserve source note dates without synthesis.",
        "source_object":"note","target_owner":"event.ecspect.note_observation",
        "target_discriminator":"identity_binding","fields":[{"source":"comment","target":"comment"}],
        "timestamps":[{"source_field":"created_time","source_datetime_field":"created_time_dt",
            "target_millis":"created_time_millis","target_datetime":"created_time_dt"}],
        "partitions":[{"source_path":"notes","tag":"contextual_note"}]})
}

#[test]
fn owned_time_pairs_retain_explicit_sources_and_destinations() -> Result<(), Error> {
    let value = declaration();
    let group: RecordGroup = serde_json::from_value(value.clone())?;
    assert_eq!(serde_json::to_value(&group)?, value);
    assert_eq!(
        group.source_paths(),
        vec![
            "notes.comment",
            "notes.created_time",
            "notes.created_time_dt"
        ]
    );
    Ok(())
}

#[test]
fn incomplete_time_pairs_are_not_silently_defaulted() -> Result<(), Error> {
    for field in [
        "source_field",
        "source_datetime_field",
        "target_millis",
        "target_datetime",
    ] {
        let mut value = declaration();
        value["timestamps"][0]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("timestamp fixture must be an object".into()))?
            .remove(field);
        assert!(serde_json::from_value::<RecordGroup>(value).is_err());
    }
    Ok(())
}
