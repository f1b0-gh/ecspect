use super::*;
use std::error::Error;
fn fixture() -> Result<Value, Box<dyn Error>> {
    Ok(serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/conversion/malware_scan/export-inputs.json"
    )))?)
}
#[test]
fn full_scan_parent_distinguishes_verified_identities_and_constructed_reference()
-> Result<(), Box<dyn Error>> {
    let fixture = fixture()?;
    let rules: Vec<Rule> = serde_json::from_value(fixture["rules"].clone())?;
    let p = parent(&rules, &fixture["source"], "user_access")?
        .ok_or("missing complete joint scan parent")?;
    assert_eq!(p.field, "malware_scan_info");
    assert_eq!(p.anchor, "event.ecspect.malware_scan");
    assert_eq!(p.object, "objects/extensions/malware_scan_context");
    assert_eq!(
        p.reference,
        "event.ecspect.security_control.malware_scan_ref"
    );
    assert_eq!(
        p.metadata["identity_members"],
        json!(["name", "uid", "uid_numeric"])
    );
    assert_eq!(p.metadata["identity_values_written"], false);
    assert_eq!(p.metadata["whole_source_validated"], false);
    assert_eq!(p.metadata["source_parent_null_or_array"], "refused");
    assert_eq!(
        p.metadata["source_members"]
            .as_object()
            .ok_or("members missing")?
            .len(),
        14
    );
    assert_eq!(
        p.metadata["trigger"]["known_caption"],
        "reported_label_preserved_with_advisory"
    );
    assert_eq!(
        p.metadata["source_attribute"],
        fixture["source"]["classes"]["user_access"]["attributes"]["malware_scan_info"]
    );
    let finding = parent(&rules, &fixture["source"], "detection_finding")?
        .ok_or("missing detection scan parent")?;
    assert_ne!(
        finding.metadata["source_attribute"]["description"],
        p.metadata["source_attribute"]["description"]
    );
    Ok(())
}
#[test]
fn scan_parent_declines_incomplete_or_mixed_ownership_contracts() -> Result<(), Box<dyn Error>> {
    let fixture = fixture()?;
    let mut cases = Vec::new();
    let mut changed = fixture.clone();
    changed["rules"]
        .as_array_mut()
        .ok_or("rules missing")?
        .pop();
    cases.push(changed);
    for (pointer, value) in [
        ("/rules/7/source_value_field", json!("num_files")),
        ("/rules/1/source_datetime_field", json!("end_time_dt")),
        (
            "/rules/1/reference_route/anchor",
            json!("event.ecspect.other_scan"),
        ),
        (
            "/rules/1/reference_route/identity/0/links/0/owner",
            json!("entity"),
        ),
        ("/rules/1/association_id", json!("trigger")),
        (
            "/rules/0/constructed_anchor_reference/binding",
            json!("security_control_firewall_rule_ref"),
        ),
        ("/rules/0/known_values/0/target_value", json!("scheduled")),
        ("/rules/4/max_decimal_bytes", json!(1024)),
        (
            "/rules/0/target_object",
            json!("objects/extensions/other_scan"),
        ),
        (
            "/source/objects/malware_scan_info/attributes/type_id/requirement",
            json!("optional"),
        ),
        (
            "/source/classes/user_access/attributes/malware_scan_info/type",
            json!("string_t"),
        ),
    ] {
        let mut changed = fixture.clone();
        *changed
            .pointer_mut(pointer)
            .ok_or("mutation path missing")? = value;
        cases.push(changed);
    }
    let mut changed = fixture.clone();
    changed["source"]["classes"]["user_access"]["attributes"]["malware_scan_info"]["is_array"] =
        json!(true);
    cases.push(changed);
    let mut changed = fixture.clone();
    changed["source"]["objects"]["malware_scan_info"]["attributes"]["additional_member"] =
        json!({"type":"string_t","requirement":"optional"});
    cases.push(changed);
    for (index, case) in cases.iter().enumerate() {
        let rules: Vec<Rule> = serde_json::from_value(case["rules"].clone())?;
        assert!(
            parent(&rules, &case["source"], "user_access")?.is_none(),
            "incorrect parent credit for case {index}"
        );
    }
    Ok(())
}
#[test]
fn scan_parent_metadata_retains_explicit_strict_label_policy() -> Result<(), Box<dyn Error>> {
    let mut fixture = fixture()?;
    fixture["rules"][0]
        .as_object_mut()
        .ok_or("enum missing")?
        .remove("label_policy");
    let rules: Vec<Rule> = serde_json::from_value(fixture["rules"].clone())?;
    let p =
        parent(&rules, &fixture["source"], "user_access")?.ok_or("strict complete scan missing")?;
    assert_eq!(
        p.metadata["trigger"]["known_caption"],
        "exact_pinned_caption"
    );
    Ok(())
}

#[test]
fn scan_parent_refuses_consistent_identity_chain_substitution() -> Result<(), Box<dyn Error>> {
    let original = fixture()?;
    let mut cases = Vec::new();
    let mut swapped = original.clone();
    for rule in swapped["rules"].as_array_mut().ok_or("rules missing")? {
        rule["reference_route"]["identity"][1]["links"] =
            rule["reference_route"]["identity"][0]["links"].clone();
    }
    cases.push(("uid-to-name".to_owned(), swapped));
    for prefix in [
        "/reference_route/identity/0/links/0",
        "/reference_route/identity/1/links/0",
        "/reference_route/uid_numeric_identity/links/0",
    ] {
        for (field, value) in [
            ("binding", json!("security_scan_other_ref")),
            ("reference", json!("other_ref")),
            ("owner", json!("entity")),
            ("field", json!("other")),
            ("scope", json!(["entity.target", "id"])),
            ("select_alternative", json!(true)),
        ] {
            let mut changed = original.clone();
            for rule in changed["rules"].as_array_mut().ok_or("rules missing")? {
                rule.pointer_mut(prefix).ok_or("reference hop missing")?[field] = value.clone();
            }
            cases.push((format!("{prefix}/{field}"), changed));
        }
    }
    for (name, changed) in cases {
        let rules: Vec<Rule> = serde_json::from_value(changed["rules"].clone())?;
        assert!(
            parent(&rules, &changed["source"], "user_access")?.is_none(),
            "consistent {name} route received parent credit"
        );
    }
    // Identity order is not semantic; all routes may use the other order.
    let mut reordered = original;
    for rule in reordered["rules"].as_array_mut().ok_or("rules missing")? {
        rule["reference_route"]["identity"]
            .as_array_mut()
            .ok_or("identities missing")?
            .reverse();
    }
    let rules: Vec<Rule> = serde_json::from_value(reordered["rules"].clone())?;
    assert!(parent(&rules, &reordered["source"], "user_access")?.is_some());
    Ok(())
}
