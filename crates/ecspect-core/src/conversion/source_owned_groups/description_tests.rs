use super::*;
use serde_json::json;

fn fixture() -> Result<(SourceOwnedGroup, Value), Error> {
    let records: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/traffic-descriptions/declaration.json"
    ))?;
    let group = SourceOwnedGroup {
        id: "traffic".into(),
        source_field: "traffic".into(),
        meaning: "Traffic reported for this observation, preserving its window.".into(),
        records,
        owners: vec![],
        roots: vec![],
    };
    let mut reference: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/traffic-descriptions/reference.json"
    ))?;
    reference["classes"] = json!({"network_activity": {"attributes": {"traffic": {
        "type": "object_t", "object_type": "network_traffic", "is_array": false,
        "description": "Traffic reported for the observation."
    }}}});
    Ok((group, reference))
}

#[test]
fn complete_traffic_field_descriptions_are_preserved() -> Result<(), Error> {
    let (group, reference) = fixture()?;
    let mut expected = BTreeMap::from([(
        "traffic".into(),
        "Traffic reported for the observation.".into(),
    )]);
    // Oracle from every member of the pinned source objects, not from the
    // constructor's declaration traversal. Missing whole member families fail.
    for (owner, prefix) in [
        ("network_traffic", "traffic"),
        ("timespan", "traffic.timespan"),
    ] {
        for (name, attr) in reference["objects"][owner]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("fixture attributes missing"))?
        {
            expected.insert(
                format!("{prefix}.{name}"),
                attr["description"]
                    .as_str()
                    .ok_or_else(|| invalid("fixture description missing"))?
                    .to_owned(),
            );
        }
    }
    assert_eq!(expected.len(), 30);
    assert_eq!(
        descriptions(&[group], &reference, "network_activity")?,
        expected
    );
    Ok(())
}

#[test]
fn missing_traffic_member_descriptions_are_rejected() -> Result<(), Error> {
    let (group, reference) = fixture()?;
    for owner in ["network_traffic", "timespan"] {
        for name in reference["objects"][owner]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("fixture attributes missing"))?
            .keys()
        {
            let mut missing = reference.clone();
            missing["objects"][owner]["attributes"][name]
                .as_object_mut()
                .ok_or_else(|| invalid("fixture attribute missing"))?
                .remove("description");
            assert!(
                descriptions(std::slice::from_ref(&group), &missing, "network_activity").is_err(),
                "missing {owner}.{name} description was silently accepted"
            );
        }
    }
    Ok(())
}
