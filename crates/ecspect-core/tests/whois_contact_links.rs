//! Grouped native link lookup must preserve every original occurrence and row.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::path::PathBuf;

#[test]
fn grouped_contacts_preserve_interleaved_rows_and_native_refusals() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/osint_inventory".into(),
        },
    )?;
    let mut event: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/expected.json"
    ))?;
    event["entity"]["target"][3] = event["entity"]["target"][2].clone();
    event["entity"]["target"][1]["ecspect"]["whois"] = json!({"contacts_reported":true});
    event["ecspect"]["target"]["whois_contact_link"] = json!([
        {"whois_ref":"/entity/target/0","contact_ref":"/entity/target/3"},
        {"whois_ref":"/entity/target/1","contact_ref":"/entity/target/2"},
        {"whois_ref":"/entity/target/0","contact_ref":"/entity/target/2"},
        {"whois_ref":"/entity/target/0","contact_ref":"/entity/target/2"}
    ]);
    let bytes = serde_json::to_vec(&event)?;
    let doc = RawDocument::parse(&bytes)?;
    assert!(plan.validate(&doc).structure_valid());
    let binding = "ecspect.target.whois_contact_link";
    let groups = plan.record_link_groups(binding, "whois_ref", "contact_ref", &doc)?;
    let rows = groups.resolve("/entity/target/0")?;
    assert_eq!(
        rows.iter().map(|r| r.target_pointer).collect::<Vec<_>>(),
        ["/entity/target/3", "/entity/target/2", "/entity/target/2"]
    );
    assert_eq!(
        rows.iter()
            .map(|r| r.link_pointer.as_str())
            .collect::<Vec<_>>(),
        [
            "/ecspect/target/whois_contact_link/0",
            "/ecspect/target/whois_contact_link/2",
            "/ecspect/target/whois_contact_link/3"
        ]
    );
    for row in &rows[..2] {
        assert_eq!(
            row.target.get("name").and_then(|node| node.string()),
            Some("A company or person")
        );
    }
    assert_eq!(groups.resolve("/entity/target/1")?.len(), 1);
    assert!(groups.resolve("/entity/target/2").is_err());
    assert!(groups.resolve("/entity/target/99").is_err());
    // The scalar API must still refuse this non-unique owner declaration.
    assert!(
        plan.record_link_index(binding, "whois_ref", "contact_ref", &doc)
            .is_err()
    );
    assert!(
        plan.record_link_groups(binding, "whois_ref", "whois_ref", &doc)
            .is_err()
    );
    assert!(
        plan.record_link_groups("missing", "whois_ref", "contact_ref", &doc)
            .is_err()
    );
    assert!(
        plan.record_link_groups(binding, "missing", "contact_ref", &doc)
            .is_err()
    );
    let singleton = plan.record_link_groups(
        "ecspect.target.indicator_whois_link",
        "indicator_ref",
        "whois_ref",
        &doc,
    )?;
    assert_eq!(
        singleton.resolve("/threat/indicator/1")?[0].target_pointer,
        "/entity/target/1"
    );
    for replacement in [
        json!([]),
        Value::Null,
        json!({}),
        json!([{"whois_ref":"/entity/target/0","contact_ref":"/entity/target/99"}]),
        json!([{"whois_ref":"/entity/target/0","contact_ref":"/entity/target/1"}]),
        json!([{"whois_ref":"/entity/target/2","contact_ref":"/entity/target/3"}]),
        json!([{"whois_ref":"/entity/target/0","contact_ref":["/entity/target/2"]}]),
    ] {
        let empty = replacement == json!([]);
        let mut invalid = event.clone();
        invalid["ecspect"]["target"]["whois_contact_link"] = replacement;
        let data = serde_json::to_vec(&invalid)?;
        let document = RawDocument::parse(&data)?;
        let result = plan.record_link_groups(binding, "whois_ref", "contact_ref", &document);
        if empty {
            assert!(result?.resolve("/entity/target/0")?.is_empty());
        } else {
            assert!(result.is_err());
        }
    }
    let mut absent = event.clone();
    absent["ecspect"]["target"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture target object".into()))?
        .remove("whois_contact_link");
    let data = serde_json::to_vec(&absent)?;
    let document = RawDocument::parse(&data)?;
    assert!(
        plan.record_link_groups(binding, "whois_ref", "contact_ref", &document)?
            .resolve("/entity/target/0")?
            .is_empty()
    );
    // Grouping must not bypass uniqueness on another declared binding.
    let mut duplicate = event.clone();
    duplicate["ecspect"]["target"]["indicator_whois_link"][1]["indicator_ref"] =
        json!("/threat/indicator/0");
    let data = serde_json::to_vec(&duplicate)?;
    let document = RawDocument::parse(&data)?;
    assert!(
        plan.record_link_groups(
            "ecspect.target.indicator_whois_link",
            "indicator_ref",
            "whois_ref",
            &document
        )
        .is_err()
    );
    let mut oversized = event;
    oversized["ecspect"]["target"]["whois_contact_link"] = json!(vec![
        json!({"whois_ref":"/entity/target/0","contact_ref":"/entity/target/2"});
        4097
    ]);
    let data = serde_json::to_vec(&oversized)?;
    let document = RawDocument::parse(&data)?;
    assert!(
        plan.record_link_groups(binding, "whois_ref", "contact_ref", &document)
            .is_err()
    );
    Ok(())
}
