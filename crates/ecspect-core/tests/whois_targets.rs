//! WHOIS admission preserves optional identities, native roles and finite values.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::path::PathBuf;

fn check(plan: &ValidationPlan, value: &Value, accepted: bool, case: &str) -> Result<(), Error> {
    let bytes = serde_json::to_vec(value)?;
    let document = RawDocument::parse(&bytes)?;
    let report = plan.validate(&document);
    assert_eq!(report.structure_valid(), accepted, "{case}: {report:?}");
    Ok(())
}

#[test]
fn whois_targets_preserve_optional_identity_and_reject_invalid_values_and_links()
-> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/osint_inventory".into(),
        },
    )?;
    let expected: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/expected.json"
    ))?;
    check(
        &plan,
        &expected,
        true,
        "complete distinct WHOIS and UID-less contacts",
    )?;
    let mut anonymous = expected.clone();
    anonymous["entity"]["target"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("WHOIS fixture must be an object".into()))?
        .remove("name");
    check(
        &plan,
        &anonymous,
        true,
        "domain is not a mandatory identity",
    )?;
    for (code, label) in [(0, "Unknown"), (99, "Vendor type")] {
        let mut value = expected.clone();
        value["entity"]["target"][2] = json!({"ecspect":{"context":{"role":"domain_contact"},"domain_contact":{"unmapped_type_code":code,"type_label":label}}});
        value["entity"]["target"][0]["ecspect"]["whois"] =
            json!({"dnssec_status_unmapped_code":code,"dnssec_status_label":label});
        check(&plan, &value, true, "explicit unmapped codes")?;
    }
    for (case, pointer, replacement) in [
        (
            "wrong WHOIS endpoint role",
            "/ecspect/target/indicator_whois_link/0/whois_ref",
            json!("/entity/target/2"),
        ),
        (
            "wrong contact endpoint role",
            "/ecspect/target/whois_contact_link/0/contact_ref",
            json!("/entity/target/1"),
        ),
        (
            "dangling owner",
            "/ecspect/target/whois_contact_link/0/whois_ref",
            json!("/entity/target/99"),
        ),
        (
            "duplicate singleton owner",
            "/ecspect/target/indicator_whois_link/1/indicator_ref",
            json!("/threat/indicator/0"),
        ),
        (
            "invalid contact subtype",
            "/entity/target/2/sub_type",
            json!("made_up"),
        ),
        (
            "missing contact type",
            "/entity/target/2",
            json!({"ecspect":{"context":{"role":"domain_contact"}}}),
        ),
        (
            "invalid fallback code",
            "/entity/target/2",
            json!({"ecspect":{"context":{"role":"domain_contact"},"domain_contact":{"unmapped_type_code":12}}}),
        ),
        (
            "invalid DNSSEC",
            "/entity/target/0/ecspect/whois/dnssec_status",
            json!("made_up"),
        ),
        (
            "contradictory DNSSEC",
            "/entity/target/0/ecspect/whois",
            json!({"dnssec_status":"signed","dnssec_status_unmapped_code":0}),
        ),
        (
            "scalar nameservers",
            "/entity/target/0/ecspect/whois/name_servers",
            json!("ns.example"),
        ),
        (
            "nontext subdomain",
            "/entity/target/0/ecspect/whois/subdomains",
            json!([7]),
        ),
        (
            "invalid abuse email",
            "/entity/target/0/ecspect/whois/abuse_email",
            json!("not an email"),
        ),
        (
            "invalid contact email",
            "/entity/target/2/ecspect/domain_contact/email",
            json!("not an email"),
        ),
        (
            "false presence marker",
            "/entity/target/0/ecspect/whois/contacts_reported",
            json!(false),
        ),
        (
            "wrong metadata owner",
            "/entity/target/0/ecspect/context/role",
            json!("domain_contact"),
        ),
        (
            "invalid date",
            "/entity/target/0/ecspect/whois/created_at_datetime",
            json!("yesterday"),
        ),
        (
            "contradictory contact type",
            "/entity/target/2/ecspect/domain_contact/unmapped_type_code",
            json!(0),
        ),
    ] {
        let mut value = expected.clone();
        if case == "contradictory contact type" {
            value["entity"]["target"][2]["ecspect"]["domain_contact"]["unmapped_type_code"] =
                replacement;
        } else {
            *value
                .pointer_mut(pointer)
                .ok_or_else(|| Error::Invalid(format!("missing fixture pointer {pointer}")))? =
                replacement;
        }
        check(&plan, &value, false, case)?;
    }
    Ok(())
}
