//! Inline authorization policies keep their occurrences and the native binding.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{FreshLinkedRecordPlan, FreshRecordPreconditions},
    evaluate,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn setup() -> Result<(Value, Value, ValidationPlan, Value), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/authorization/fixture.json"
    ))?;
    let selection: Selection = serde_json::from_value(fixture["selection"].clone())?;
    let native = ValidationPlan::compile(&Catalogue::load(&root)?, &selection)?;
    let reference = evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
    let mut declaration = fixture["existing_link_attempt"].clone();
    let policy = declaration["linked_records"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("policy fixture missing".into()))?;
    policy.remove("owner_endpoint");
    policy.remove("target_endpoint");
    policy.insert(
        "inline_reference".into(),
        json!({
            "source":"event.ecspect.security_control.authorizations.policy_ref",
            "select_alternative":true
        }),
    );
    Ok((fixture, reference, native, declaration))
}
fn guard(source: &[u8], context: &[u8]) -> FreshRecordPreconditions {
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    FreshRecordPreconditions {
        source_sha256: hash(source),
        context_sha256: hash(context),
    }
}
fn project(
    plan: &FreshLinkedRecordPlan<'_>,
    source: &Value,
    context: &Value,
) -> Result<ecspect_core::conversion::FreshLinkedRecordResult, Error> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    plan.project(&source, &context, &guard(&source, &context))
        .map_err(|error| Error::Invalid(format!("inline conversion refused: {error:?}")))
}

#[test]
fn complete_inline_policies_keep_distinct_occurrences_and_exact_values() -> Result<(), Error> {
    let (fixture, reference, native, declaration) = setup()?;
    let plan = FreshLinkedRecordPlan::compile(&declaration, &reference, "account_change", &native)?;
    let out = project(&plan, &fixture["source"], &fixture["context"])?;
    assert_eq!(
        serde_json::from_str::<Value>(&out.candidate)?,
        fixture["expected_full"]
    );
    assert!(
        native
            .validate_raw(out.candidate.as_bytes())?
            .structure_valid()
    );
    for index in 0..2 {
        assert!(out.references.iter().any(|pair| pair.source
            == format!("/authorizations/{index}/policy")
            && pair.target
                == format!("/event/ecspect/security_control/authorizations/{index}/policy_ref")));
        assert!(
            out.unconverted_source_paths
                .contains(&format!("/authorizations/{index}/policy/vendor_hint"))
        );
        assert!(
            !out.unconverted_source_paths
                .contains(&format!("/authorizations/{index}/policy"))
        );
    }
    assert_eq!(
        project(&plan, &fixture["source"], &fixture["context"])?.candidate,
        out.candidate
    );
    let source = serde_json::to_vec(&fixture["source"])?;
    let context = serde_json::to_vec(&fixture["context"])?;
    assert!(
        plan.project(&source, out.candidate.as_bytes(), &guard(&source, &context))
            .is_err()
    );
    let appended = project(&plan, &fixture["source"], &fixture["expected_full"])?;
    let value: Value = serde_json::from_str(&appended.candidate)?;
    assert_eq!(value["entity"]["target"].as_array().map(Vec::len), Some(4));
    assert_eq!(value["group"].as_array().map(Vec::len), Some(4));
    let authorizations = &value["event"]["ecspect"]["security_control"]["authorizations"];
    assert_eq!(authorizations[0]["policy_ref"], "/entity/target/0");
    assert_eq!(authorizations[1]["policy_ref"], "/entity/target/1");
    assert_eq!(authorizations[2]["policy_ref"], "/entity/target/2");
    assert_eq!(authorizations[3]["policy_ref"], "/entity/target/3");
    Ok(())
}

#[test]
fn inline_declarations_refuse_ambiguous_modes_and_wrong_native_authority() -> Result<(), Error> {
    let (_, reference, native, declaration) = setup()?;
    FreshLinkedRecordPlan::compile(&declaration, &reference, "account_change", &native)?;
    for (path, value) in [
        (
            "/linked_records/0/owner_endpoint",
            json!("authorization_ref"),
        ),
        ("/linked_records/0/target_endpoint", json!("policy_ref")),
        ("/linked_records/0/binding", json!("missing_binding")),
        ("/linked_records/0/source_array", json!(true)),
        ("/linked_records/0/inline_reference", Value::Null),
        (
            "/linked_records/0/inline_reference/source",
            json!("event.ecspect.security_control.authorizations.decision"),
        ),
        (
            "/linked_records/0/inline_reference/source",
            json!("event.ecspect.security_control.other.policy_ref"),
        ),
        (
            "/linked_records/0/inline_reference/select_alternative",
            json!(false),
        ),
        ("/linked_records/0/scope/1", json!("whois")),
    ] {
        let mut bad = declaration.clone();
        // Insert new leaves as well as replacing existing ones.
        let (parent, key) = path
            .rsplit_once('/')
            .ok_or_else(|| Error::Invalid("test path".into()))?;
        let owner = bad
            .pointer_mut(parent)
            .ok_or_else(|| Error::Invalid("test owner".into()))?;
        if let Some(object) = owner.as_object_mut() {
            object.insert(key.into(), value);
        } else {
            owner[key
                .parse::<usize>()
                .map_err(|_| Error::Invalid("test index".into()))?] = value;
        }
        assert!(
            FreshLinkedRecordPlan::compile(&bad, &reference, "account_change", &native).is_err(),
            "accepted {path}"
        );
    }
    let mut collision = declaration.clone();
    collision["fields"][0]["target"] = json!("policy_ref");
    assert!(
        FreshLinkedRecordPlan::compile(&collision, &reference, "account_change", &native).is_err()
    );
    Ok(())
}

#[test]
fn inline_policies_refuse_malformed_sources_and_dangling_original_links() -> Result<(), Error> {
    let (fixture, reference, native, declaration) = setup()?;
    let plan = FreshLinkedRecordPlan::compile(&declaration, &reference, "account_change", &native)?;
    for invalid in [Value::Null, json!([]), json!("policy"), json!(42)] {
        let mut bad = fixture["source"].clone();
        bad["authorizations"][0]["policy"] = invalid;
        assert!(project(&plan, &bad, &fixture["context"]).is_err());
    }
    let mut absent = fixture["source"].clone();
    for authorization in absent["authorizations"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture array".into()))?
    {
        authorization
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture object".into()))?
            .remove("policy");
    }
    assert_eq!(
        serde_json::from_str::<Value>(&project(&plan, &absent, &fixture["context"])?.candidate)?,
        fixture["expected_decisions"]
    );
    let mut dangling = fixture["expected_decisions"].clone();
    dangling["event"]["ecspect"]["security_control"]["authorizations"][0]["policy_ref"] =
        json!("/entity/target/0");
    assert!(project(&plan, &fixture["source"], &dangling).is_err());
    let mut oversized = fixture["source"].clone();
    oversized["authorizations"] = json!(vec![json!({"decision":"reported"}); 4097]);
    assert!(project(&plan, &oversized, &fixture["context"]).is_err());
    oversized["authorizations"] = json!([{"decision":"x".repeat(1024 * 1024)}]);
    assert!(project(&plan, &oversized, &fixture["context"]).is_err());
    let mut bad_group = fixture["source"].clone();
    bad_group["authorizations"][1]["policy"]["group"]["uid_numeric"] = json!("not numeric");
    assert!(project(&plan, &bad_group, &fixture["context"]).is_err());
    Ok(())
}
