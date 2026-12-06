//! A conversion shares its linked declaration budget across operation families.
use super::*;
use serde_json::{Value, json};

fn declaration(anchored_count: usize) -> Result<Spec, Error> {
    let links: Vec<Value> = (0..anchored_count).map(|i| json!({
        "source":format!("child_{i}"),"source_record":"child",
        "target_collection":format!("pool_{i}"),"scope":["role","child"],
        "binding":format!("links_{i}"),"owner_endpoint":"owner_ref","target_endpoint":"child_ref",
        "fields":[{"source":"name","target":"name"}]
    })).collect();
    let fresh: Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/conversion/whois/fresh-declaration.json"
    ))?;
    Ok(serde_json::from_value(json!({
        "format_version":1,"id":"budget.shared",
        "source":{"version":"1.9.0","nickel_sha256":"a".repeat(64),"class":"email_activity","class_uid":4009},
        "routes":[{"source_activities":[0,99],"target":{"kind":"record","definition":"records/unclassified"}}],
        "rules":[],
        "anchored_record_groups":[{
            "id":"anchored","meaning":"Independently owned anchored records.",
            "source_path":"email","source_object":"email","source_identity":"uid",
            "source_collection":"records","source_record":"record","anchor":"email_anchor",
            "identity_link":{"binding":"email_binding","reference":"email_ref","owner":"email","field":"id"},
            "target_collection":"records","fields":[],"linked_records":links
        }],
        "fresh_records":{"id":"fresh","meaning":"Distinct WHOIS and contact occurrences.","records":fresh}
    }))?)
}

#[test]
fn fresh_descendants_share_the_conversion_wide_link_budget() -> Result<(), Error> {
    // The retained fresh fixture has one WHOIS and one nested contact declaration.
    // Fourteen anchored declarations plus those two fit; fifteen plus two do not.
    declaration(14)?.check()?;
    let error = declaration(15)?.check().err().ok_or_else(|| {
        Error::Invalid("seventeen aggregate linked declarations were admitted".into())
    })?;
    assert!(
        error
            .to_string()
            .contains("conversion link declaration limit"),
        "{error}"
    );
    Ok(())
}
