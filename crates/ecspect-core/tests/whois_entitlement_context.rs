//! WHOIS enrichment must not become the subject of an entitlement operation.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::path::PathBuf;

fn check(plan: &ValidationPlan, value: &Value, wanted: bool, case: &str) -> Result<(), Error> {
    let bytes = serde_json::to_vec(value)?;
    let raw = RawDocument::parse(&bytes)?;
    let report = plan.validate(&raw);
    assert_eq!(report.structure_valid(), wanted, "{case}: {report:?}");
    Ok(())
}

#[test]
fn entitlement_user_subject_accepts_whois_without_relaxing_subject_requirements()
-> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/identity/entitlement_change".into(),
            activity: "policy_attach".into(),
            profiles: vec!["profiles/identity/event_aggregation".into()],
        },
    )?;
    let original = json!({"@timestamp":"2026-11-20T12:00:00Z","ecspect":{"activity":"policy_attach","class":"entitlement_change"},"event":{"category":["iam"],"dataset":"qualification.whois.entitlement","kind":"event"},"rule":{"name":"independent-policy"},"user":{"target":{"name":"independent-grantee"}}});
    check(&plan, &original, true, "independent original subject")?;
    let mut enriched = original;
    enriched["threat"] = json!({"indicator":[{"name":"example.test","type":"domain-name"}]});
    enriched["entity"] = json!({"target":[{"ecspect":{"context":{"role":"whois"},"whois":{"contacts_reported":true}}},{"sub_type":"registrant","ecspect":{"context":{"role":"domain_contact"},"location":{"is_on_premises":false}}}]});
    enriched["ecspect"]["target"] = json!({"indicator_whois_link":[{"indicator_ref":"/threat/indicator/0","whois_ref":"/entity/target/0"}],"whois_contact_link":[{"whois_ref":"/entity/target/0","contact_ref":"/entity/target/1"}]});
    for outcome in [None, Some("success"), Some("failure"), Some("unknown")] {
        let mut candidate = enriched.clone();
        if let Some(outcome) = outcome {
            candidate["event"]["outcome"] = json!(outcome);
        }
        check(
            &plan,
            &candidate,
            true,
            "WHOIS under conditional user subject",
        )?;
        let mut missing = candidate.clone();
        missing
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("object fixture required".into()))?
            .remove("user");
        check(
            &plan,
            &missing,
            false,
            "WHOIS must not satisfy missing user subject",
        )?;
        let mut other_role = candidate;
        other_role["entity"]["target"][0]["ecspect"]["context"]["role"] = json!("whois_typo");
        check(
            &plan,
            &other_role,
            false,
            "unregistered role remains refused",
        )?;
    }
    Ok(())
}
