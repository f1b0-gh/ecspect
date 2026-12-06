//! Shared WHOIS metadata must not be attached to an unrelated native target role.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::path::PathBuf;
#[test]
fn fallback_whois_and_contact_metadata_require_their_own_roles() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Record {
            definition: "records/unclassified".into(),
        },
    )?;
    let base = json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"event","action":"observed","dataset":"qualification.whois"},"ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id","reason":"unknown_value","source_value":"99"}]}},"entity":{"target":[{"name":"reported","ecspect":{"context":{"role":"resource"}}}]}});
    let check = |value: &Value| -> Result<bool, Error> {
        let bytes = serde_json::to_vec(value)?;
        let raw = RawDocument::parse(&bytes)?;
        Ok(plan.validate(&raw).structure_valid())
    };
    assert!(check(&base)?, "independent resource control must be valid");
    for (role, key, body) in [
        ("whois", "whois", json!({"isp":"reported ISP"})),
        (
            "domain_contact",
            "domain_contact",
            json!({"unmapped_type_code":0}),
        ),
    ] {
        let mut valid = base.clone();
        valid["entity"]["target"][0]["ecspect"]["context"]["role"] = json!(role);
        valid["entity"]["target"][0]["ecspect"][key] = body.clone();
        assert!(check(&valid)?, "{role} control");
        let mut wrong = base.clone();
        wrong["entity"]["target"][0]["ecspect"][key] = body.clone();
        assert!(
            !check(&wrong)?,
            "unrelated resource role accepted WHOIS/contact metadata"
        );
        let mut missing_role = valid.clone();
        missing_role["entity"]["target"][0]["ecspect"]["context"] = json!({});
        assert!(
            !check(&missing_role)?,
            "{role} metadata without a role was admitted"
        );
        let mut paired = valid.clone();
        paired["entity"]["target"] =
            json!([base["entity"]["target"][0], valid["entity"]["target"][0]]);
        assert!(
            check(&paired)?,
            "independent resource and {role} occurrences"
        );
        paired["entity"]["target"][0]["ecspect"][key] = body;
        assert!(
            !check(&paired)?,
            "a sibling {role} authorized the wrong occurrence"
        );
    }
    Ok(())
}
