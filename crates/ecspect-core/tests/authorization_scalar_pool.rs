//! Extending a scalar pool must preserve the original owner and expose relocation.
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

#[test]
fn fresh_authorization_preserves_scalar_subject_and_refuses_broken_original_links()
-> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/admin_group_inventory".into(),
        },
    )?;
    let reference = evaluate(&root.join("reference/ocsf/1.9.0.ncl"), None)?;
    let fixture: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/authorization/fixture.json"
    ))?;
    let contexts: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/class-contexts.json"
    ))?;
    let context = contexts["groups"]
        .as_array()
        .and_then(|groups| {
            groups
                .iter()
                .find(|g| g["id"] == "ocsf.admin_group_query.whois.admin_group_inventory")
        })
        .and_then(|group| group["cases"].as_array())
        .and_then(|cases| cases.iter().find(|case| case["activity"] == 1))
        .map(|case| case["context"].clone())
        .ok_or_else(|| Error::Invalid("independent context missing".into()))?;
    let mut declaration = fixture["existing_link_attempt"].clone();
    let policy = declaration["linked_records"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("policy fixture missing".into()))?;
    policy.remove("owner_endpoint");
    policy.remove("target_endpoint");
    policy.insert("inline_reference".into(),json!({"source":"event.ecspect.security_control.authorizations.policy_ref","select_alternative":true}));
    let plan =
        FreshLinkedRecordPlan::compile(&declaration, &reference, "admin_group_query", &native)?;
    let mut source = fixture["source"].clone();
    source["class_uid"] = json!(5009);
    let raw = serde_json::to_vec(&source)?;
    let ctx = serde_json::to_vec(&context)?;
    assert!(native.validate_raw(&ctx)?.structure_valid());
    let preconditions = guard(&raw, &ctx);
    let mut referenced = context.clone();
    // Actual catalogue bindings: group_primary_subject and group_type_value.
    referenced["group"]["ecspect"] = json!({"group":{
        "privilege_layout":"references", "primary_subject_ref":"/group",
        "type_ref":"/entity/sub_type/0"
    }});
    referenced["entity"] = json!({"sub_type":["independent-administrative-type"]});
    let linked = serde_json::to_vec(&referenced)?;
    let report = native.validate_raw(&linked)?;
    assert!(
        report.structure_valid(),
        "reference control must start valid: {}",
        serde_json::to_string(&report)?
    );
    let result = plan
        .project(&raw, &ctx, &preconditions)
        .map_err(|error| Error::Invalid(format!("scalar subject append refused: {error:?}")))?;
    let expected_full = &fixture["expected_full"];
    let mut expected = context.clone();
    expected["group"] = json!([
        context["group"],
        expected_full["group"][0],
        expected_full["group"][1]
    ]);
    expected["entity"] = expected_full["entity"].clone();
    expected["event"]["ecspect"] = expected_full["event"]["ecspect"].clone();
    let mut links = expected_full["ecspect"]["target"]["classification_policy_group_link"].clone();
    links[0]["group_ref"] = json!("/group/1");
    links[1]["group_ref"] = json!("/group/2");
    expected["ecspect"]["target"]["classification_policy_group_link"] = links;
    assert_eq!(serde_json::from_str::<Value>(&result.candidate)?, expected);
    assert!(
        native
            .validate_raw(result.candidate.as_bytes())?
            .structure_valid()
    );
    assert_eq!(result.source_sha256, preconditions.source_sha256);
    assert_eq!(result.context_sha256, preconditions.context_sha256);
    assert_eq!(
        serde_json::to_value(&result)?["context_relocations"],
        json!([{"source":"/group","target":"/group/0"}])
    );
    let replay = plan
        .project(&raw, &ctx, &preconditions)
        .map_err(|e| Error::Invalid(format!("replay refused: {e:?}")))?;
    assert_eq!(replay.candidate, result.candidate);
    assert!(
        plan.project(&raw, result.candidate.as_bytes(), &preconditions)
            .is_err()
    );
    let second = plan
        .project(
            &raw,
            result.candidate.as_bytes(),
            &guard(&raw, result.candidate.as_bytes()),
        )
        .map_err(|e| Error::Invalid(format!("explicit second append refused: {e:?}")))?;
    let second_value: Value = serde_json::from_str(&second.candidate)?;
    assert_eq!(second_value["group"].as_array().map(Vec::len), Some(5));
    assert_eq!(second_value["group"][0], context["group"]);
    assert_eq!(
        second_value["ecspect"]["target"]["classification_policy_group_link"][2]["group_ref"],
        "/group/3"
    );
    assert!(serde_json::to_value(&second)?["context_relocations"].is_null());
    for events in [None, Some(json!([])), Some(json!([{"decision":"review"}]))] {
        let mut partial = source.clone();
        if let Some(events) = events {
            partial["authorizations"] = events;
        } else {
            partial
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("source fixture missing".into()))?
                .remove("authorizations");
        }
        let bytes = serde_json::to_vec(&partial)?;
        let result = plan
            .project(&bytes, &ctx, &guard(&bytes, &ctx))
            .map_err(|e| Error::Invalid(format!("unextended subject refused: {e:?}")))?;
        let value: Value = serde_json::from_str(&result.candidate)?;
        assert_eq!(value["group"], context["group"]);
        assert!(serde_json::to_value(&result)?["context_relocations"].is_null());
    }
    assert!(
        plan.project(&raw, &linked, &guard(&raw, &linked)).is_err(),
        "an original native link must not be silently invalidated or retargeted"
    );
    let mut opaque = context.clone();
    opaque["labels"] = json!({"literal_pointer":"/group"});
    let bytes = serde_json::to_vec(&opaque)?;
    let literal = plan
        .project(&raw, &bytes, &guard(&raw, &bytes))
        .map_err(|e| Error::Invalid(format!("opaque pointer text refused: {e:?}")))?;
    assert_eq!(
        serde_json::from_str::<Value>(&literal.candidate)?["labels"]["literal_pointer"],
        "/group"
    );
    for wrong in [Value::Null, json!(7), json!([null])] {
        let mut invalid = context.clone();
        invalid["group"] = wrong;
        let bytes = serde_json::to_vec(&invalid)?;
        assert!(plan.project(&raw, &bytes, &guard(&raw, &bytes)).is_err());
    }
    Ok(())
}
