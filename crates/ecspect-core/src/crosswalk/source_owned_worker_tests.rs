use super::*;

#[test]
fn source_owned_receipt_retains_every_authored_projection_and_refuses_drift() -> Result<(), Error> {
    let declaration: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/conversion/attack-export/declaration.json"
    ))?;
    let descriptions = json!({});
    let receipt = json!({
        "identity":{"id":declaration["id"],"catalogue_sha256":"catalogue","rule_sha256":"rule","source":declaration["source"]},
        "routes":declaration["routes"],"rules":[],"source_descriptions":descriptions,
        "source_owned_groups":declaration["source_owned_groups"]
    });
    let check = |value: &Value| {
        check_receipt(
            &serde_json::to_vec(value)?,
            &declaration,
            "ocsf.email_activity.attacks",
            "catalogue",
            "rule",
            &descriptions,
        )
    };
    let result = check(&receipt);
    assert!(
        result.is_ok(),
        "complete authored group must survive worker verification: {result:?}"
    );
    for (pointer, changed) in [
        ("/source_owned_groups/0/source_field", json!("findings")),
        ("/source_owned_groups/0/meaning", json!("different meaning")),
        (
            "/source_owned_groups/0/records/source_object",
            json!("technique"),
        ),
        (
            "/source_owned_groups/0/records/event_binding",
            json!("other"),
        ),
        (
            "/source_owned_groups/0/records/target_collection",
            json!("other"),
        ),
        ("/source_owned_groups/0/records/companions", json!([])),
        (
            "/source_owned_groups/0/records/children/0/source",
            json!("sub_technique"),
        ),
        (
            "/source_owned_groups/0/records/children/0/fields/1/encoding",
            json!("text"),
        ),
        (
            "/source_owned_groups/0/records/children/0/fields/1/carrier",
            json!("threat.technique.id"),
        ),
        ("/source_owned_groups", json!([])),
    ] {
        let mut wrong = receipt.clone();
        *wrong
            .pointer_mut(pointer)
            .ok_or_else(|| invalid("fixture pointer"))? = changed;
        assert!(check(&wrong).is_err(), "changed {pointer}");
    }
    let mut absent = receipt.clone();
    absent
        .as_object_mut()
        .ok_or_else(|| invalid("fixture object"))?
        .remove("source_owned_groups");
    assert!(check(&absent).is_err());
    Ok(())
}
