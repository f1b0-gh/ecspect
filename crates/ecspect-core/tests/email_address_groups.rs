//! Independent end-to-end expectation for the coordinated address writer.
#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};

fn project(plan: &ConversionPlan, source: &Value, context: &Value) -> Result<Option<Value>, Error> {
    let raw = serde_json::to_vec(source)?;
    let supplied = serde_json::to_vec(context)?;
    let result = plan.project(&raw, &supplied)?;
    assert_eq!(result.original, raw);
    assert_eq!(result.context, supplied);
    assert!(!result.report.complete_source_conversion);
    if let Some(candidate) = &result.candidate {
        assert!(result.report.refusal.is_none());
        assert!(
            result
                .report
                .target_validation
                .as_ref()
                .is_some_and(|v| v.structure_valid())
        );
        Ok(Some(serde_json::from_str(candidate)?))
    } else {
        assert!(result.report.refusal.is_some());
        Ok(None)
    }
}

fn check_effects(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    state: &str,
    absent_cc: bool,
    owner: &str,
) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    let supplied = serde_json::to_vec(context)?;
    let output = plan.project(&raw, &supplied)?;
    assert!(output.candidate.is_some());
    let report = serde_json::to_value(output.report)?;
    let group = &report["reference_value_groups"][0];
    assert_eq!(
        group["identity"],
        json!({
            "source":"/email/message_uid", "target":format!("{owner}/message_id"),
            "reference":"/ecspect/target/email_source/message_uid_ref",
            "binding":"email_source_message_uid_ref"
        })
    );
    let effects = group["fields"]
        .as_array()
        .ok_or_else(|| Error::Invalid("missing field effects".into()))?;
    let actual: std::collections::BTreeMap<_, _> = effects
        .iter()
        .map(|e| {
            (
                e["target"].as_str().unwrap_or_default().to_owned(),
                e["effect"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    let mut wanted = std::collections::BTreeMap::new();
    for carrier in ["from", "to", "cc", "bcc", "reply_to", "sender"] {
        wanted.insert(
            format!("{owner}/{carrier}/address"),
            if absent_cc && carrier == "cc" {
                "absent"
            } else {
                state
            }
            .to_owned(),
        );
    }
    for reference in [
        "from_ref",
        "from_list_refs",
        "to_refs",
        "cc_refs",
        "bcc_refs",
        "reply_to_ref",
        "reply_to_list_refs",
        "sender_ref",
        "delivered_to_ref",
        "delivered_to_list_refs",
        "smtp_to_refs",
    ] {
        wanted.insert(
            format!("/ecspect/target/email_source/{reference}"),
            if absent_cc && reference == "cc_refs" {
                "absent"
            } else {
                state
            }
            .to_owned(),
        );
    }
    assert_eq!(effects.len(), 17, "no duplicated shared carriers");
    assert_eq!(actual, wanted);
    assert_eq!(
        group["inserted_fields"],
        json!(if state == "created" {
            if absent_cc { 15 } else { 17 }
        } else {
            0
        })
    );
    Ok(())
}

fn activity(value: &mut Value, id: u64) {
    if (1..=5).contains(&id) {
        value["ecspect"]["activity"] = json!(match id {
            1 => "send",
            2 => "receive",
            3 => "scan",
            4 => "trace",
            _ => "relay",
        });
    } else {
        if let Some(native) = value["ecspect"].as_object_mut() {
            native.remove("class");
            native.remove("activity");
        }
        value["ecspect"]["normalization"] = json!({"unmapped":[{
            "source_field":"activity_id","reason":"unknown_value","source_value":id.to_string()
        }]});
    }
}

#[test]
fn address_group_preserves_roles_order_duplicates_identity_and_conflicts() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let start = Instant::now();
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, "ocsf.email_activity.addresses")?;
    println!("preparation_seconds={:.6}", start.elapsed().as_secs_f64());
    let start = Instant::now();
    let source: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-addresses/source.json"
    ))?;
    let context: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-addresses/context.json"
    ))?;
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-addresses/expected.json"
    ))?;

    check_effects(&plan, &source, &context, "created", false, "/email")?;
    check_effects(&plan, &source, &expected, "confirmed", false, "/email")?;

    // These literals distinguish To, delivery and SMTP while retaining repeated
    // references to a shared value. Replacing all roles with the To list fails.
    for id in [1, 2, 3, 4, 5, 0, 99] {
        let mut source = source.clone();
        source["activity_id"] = json!(id);
        let mut context = context.clone();
        let mut expected = expected.clone();
        activity(&mut context, id);
        activity(&mut expected, id);
        assert_eq!(
            project(&plan, &source, &context)?,
            Some(expected.clone()),
            "activity {id}"
        );
        assert_eq!(
            project(&plan, &source, &expected)?,
            Some(expected),
            "replay {id}"
        );
    }

    for identity in [Value::Null, json!(""), json!(" "), json!("another-message")] {
        let mut source = source.clone();
        source["email"]["message_uid"] = identity;
        assert!(project(&plan, &source, &context)?.is_none());
    }
    let mut no_identity = source.clone();
    no_identity["email"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .remove("message_uid");
    assert!(project(&plan, &no_identity, &context)?.is_none());

    for field in [
        "from",
        "from_list",
        "to",
        "cc",
        "bcc",
        "reply_to",
        "reply_to_list",
        "sender",
        "delivered_to",
        "delivered_to_list",
        "smtp_to",
    ] {
        let mut invalid = source.clone();
        invalid["email"][field] = Value::Null;
        assert!(
            project(&plan, &invalid, &context)?.is_none(),
            "null {field}"
        );
        invalid["email"][field] = if source["email"][field].is_array() {
            json!(["Name <x@example.test>"])
        } else {
            json!("Name <x@example.test>")
        };
        assert!(
            project(&plan, &invalid, &context)?.is_none(),
            "domain {field}"
        );
        invalid["email"][field] = if source["email"][field].is_array() {
            json!("x@example.test")
        } else {
            json!(["x@example.test"])
        };
        assert!(
            project(&plan, &invalid, &context)?.is_none(),
            "shape {field}"
        );
    }
    let mut not_member = source.clone();
    not_member["email"]["from_list"] = json!(["other@example.test"]);
    assert!(project(&plan, &not_member, &context)?.is_none());

    let mut absent = source.clone();
    absent["email"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .remove("cc");
    check_effects(&plan, &absent, &context, "created", true, "/email")?;
    let mut absent_expected = expected.clone();
    absent_expected["email"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .remove("cc");
    absent_expected["ecspect"]["target"]["email_source"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .remove("cc_refs");
    assert_eq!(project(&plan, &absent, &context)?, Some(absent_expected));
    assert!(
        project(&plan, &absent, &expected)?.is_none(),
        "source-less managed facts"
    );
    let mut empty = source.clone();
    empty["email"]["cc"] = json!([]);
    let mut empty_expected = expected.clone();
    empty_expected["email"]["cc"]["address"] = json!([]);
    empty_expected["ecspect"]["target"]["email_source"]["cc_refs"] = json!([]);
    assert_eq!(project(&plan, &empty, &context)?, Some(empty_expected));

    let mut conflict = context.clone();
    conflict["email"]["to"] = json!({"address":["independent@example.test"]});
    assert!(project(&plan, &source, &conflict)?.is_none());
    let mut conflict = context.clone();
    conflict["ecspect"]["target"]["email_source"]["smtp_to_refs"] = json!(["/related/user/0"]);
    assert!(project(&plan, &source, &conflict)?.is_none());
    let mut blocked = context.clone();
    blocked["email"]["from"] = json!("opaque scalar");
    assert!(project(&plan, &source, &blocked)?.is_none());
    let mut wrong_message = context.clone();
    wrong_message["ecspect"]["target"]["email_source"]["message_uid_ref"] =
        json!("/related/user/0");
    assert!(project(&plan, &source, &wrong_message)?.is_none());
    let other = json!({"message_id":"other-message", "from":{"address":["other@example.test"]},
        "ecspect":{"context":{"role":"source_email"},"source":{"context":"osint",
        "parent_ref":"/threat/indicator","from_ref":"/email/0/from/address/0"}}});
    let indicator = json!({"indicator":{"type":"email-addr","email":{"address":"other@example.test"},
        "ecspect":{"indicator":{"email_ref":"/email/0/ecspect/source"}}}});
    let mut multiple = context.clone();
    multiple["email"] = json!([other.clone(), context["email"].clone()]);
    multiple["threat"] = indicator.clone();
    multiple["ecspect"]["target"]["email_source"]["message_uid_ref"] = json!("/email/1/message_id");
    check_effects(&plan, &source, &multiple, "created", false, "/email/1")?;
    let mut multiple_expected = expected.clone();
    multiple_expected["email"] = json!([other, expected["email"].clone()]);
    multiple_expected["threat"] = indicator;
    for value in multiple_expected["ecspect"]["target"]["email_source"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture references".into()))?
        .values_mut()
    {
        if let Some(pointer) = value.as_str().filter(|s| s.starts_with("/email/")) {
            *value = json!(pointer.replacen("/email/", "/email/1/", 1));
        } else if let Some(references) = value.as_array_mut() {
            for reference in references {
                let pointer = reference
                    .as_str()
                    .ok_or_else(|| Error::Invalid("fixture pointer".into()))?;
                *reference = json!(pointer.replacen("/email/", "/email/1/", 1));
            }
        }
    }
    assert_eq!(project(&plan, &source, &multiple)?, Some(multiple_expected));
    let mut large = source.clone();
    large["email"]["smtp_to"] = json!(vec!["small@example.test"; 30000]);
    let raw_large = serde_json::to_vec(&large)?;
    ecspect_core::raw_document::RawDocument::parse(&raw_large)?;
    let supplied_context = serde_json::to_vec(&context)?;
    let refused = plan.project(&raw_large, &supplied_context)?;
    assert!(refused.candidate.is_none());
    assert!(matches!(
        refused.report.refusal,
        Some(ecspect_core::conversion::Refusal::OutputLimit)
    ));
    let supplied = format!(
        "{{\"opaque\":{{\"wide\":1e999,\"negative_zero\":-0.00}},{tail}",
        tail = serde_json::to_string(&context)?
            .strip_prefix('{')
            .ok_or_else(|| Error::Invalid("fixture object".into()))?
    );
    let raw = serde_json::to_vec(&source)?;
    let exact = plan.project(&raw, supplied.as_bytes())?;
    assert_eq!(exact.context, supplied.as_bytes());
    let candidate = exact
        .candidate
        .ok_or_else(|| Error::Invalid("exact-number context refused".into()))?;
    let parsed = ecspect_core::raw_document::RawDocument::parse(candidate.as_bytes())?;
    let opaque = parsed
        .root()
        .get("opaque")
        .ok_or_else(|| Error::Invalid("opaque field removed".into()))?;
    assert_eq!(
        opaque.get("wide").and_then(|n| n.number_token()),
        Some("1e999")
    );
    assert_eq!(
        opaque.get("negative_zero").and_then(|n| n.number_token()),
        Some("-0.00")
    );
    println!("assertions_seconds={:.6}", start.elapsed().as_secs_f64());
    Ok(())
}

#[test]
fn another_writer_cannot_replace_the_original_message_identity() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let mut declaration: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-addresses/declaration.json"
    ))?;
    declaration["rules"] = json!([{
        "operation":"object_text", "association_id":"replace_identity",
        "source_field":"email", "source_descend":[], "source_object":"email",
        "source_value_field":"raw_header", "target_path":"email.message_id",
        "target_object":"objects/native/email", "target_kind":"wildcard",
        "target_encoding":"scalar", "target_validation":"supplied_context",
        "witnesses":[{"source_depth":0,"source_field":"message_uid","target_depth":0,"target_field":"subject"}],
        "meaning":"Negative control: another explicitly associated writer replaces the independent message identity."
    }]);
    let nickel = format!(
        "std.deserialize 'Json {}",
        serde_json::to_string(&serde_json::to_string(&declaration)?)?
    );
    let result = ConversionPlan::compile(&catalogue, nickel.as_bytes());
    assert!(
        result.is_err(),
        "a coordinated group must protect its independent identity from every writer"
    );
    if let Err(error) = result {
        println!("{error}");
    }
    Ok(())
}
