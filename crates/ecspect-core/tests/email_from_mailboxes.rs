//! Explicit message ownership and inclusion for the pinned From-mailbox domain.
#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};
fn root() -> PathBuf {
    std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}
fn context(activity: u64) -> Value {
    let mut v = json!({"@timestamp":"2026-11-26T00:00:00Z","message":"raw kept","event":{"kind":"event","dataset":"qualification.email_from_mailboxes","action":"vendor.mail","sequence":9007199254740993_i64,"ecspect":{"source_schema":{"classification":{"schema_class":"email_activity"}}}},
 "email":{"message_id":"message-1","subject":"kept","from":{"address":["alice@example.test"]},"ecspect":{"from_mailboxes":{"binding":"mailbox_display"}}},
 "ecspect":{"target":{"email_source":{"source_class":"message","message_uid_ref":"/email/message_id","from_ref":"/email/from/address/0","direction_unmapped_code":0}}}});
    if (1..=5).contains(&activity) {
        v["event"]["category"] = json!(["email"]);
        v["ecspect"]["class"] = json!("email");
        v["ecspect"]["activity"] = json!(match activity {
            1 => "send",
            2 => "receive",
            3 => "scan",
            4 => "trace",
            _ => "relay",
        });
    } else {
        v["ecspect"]["normalization"] = json!({"unmapped":[{"source_field":"activity_id","reason":"unknown_value","source_value":activity.to_string()}]});
    }
    v
}
fn project_report(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    target: Option<&str>,
) -> Result<(Option<Value>, Option<ecspect_core::conversion::Refusal>), Error> {
    let raw = serde_json::to_vec(source)?;
    let supplied = serde_json::to_vec(context)?;
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let declarations = BTreeMap::from([(
        "email_from_mailboxes".into(),
        AssociationDeclaration {
            source_sha256: hash(&raw),
            context_sha256: hash(&supplied),
            pairs: target
                .into_iter()
                .map(|target| OccurrencePair {
                    source: "/email".into(),
                    target: target.into(),
                })
                .collect(),
        },
    )]);
    let result = plan.project_with_associations(&raw, &supplied, &declarations)?;
    assert_eq!(result.original, raw);
    assert_eq!(result.context, supplied);
    assert!(!result.report.complete_source_conversion);
    if result.candidate.is_none() {
        eprintln!("refusal={:?}", result.report.refusal);
    }
    let candidate = result
        .candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()?;
    Ok((candidate, result.report.refusal))
}
fn project(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    target: Option<&str>,
) -> Result<Option<Value>, Error> {
    project_report(plan, source, context, target).map(|(candidate, _)| candidate)
}
#[test]
fn from_mailboxes_keep_message_identity_membership_absence_and_native_domain() -> Result<(), Error>
{
    let catalogue = Catalogue::load(&root())?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.email_activity.from_mailboxes")?;
    assert_eq!(plan.identity().id, "ocsf.email_activity.from_mailboxes");
    for activity in [1, 0, 99, 2, 3, 4, 5] {
        let ctx = context(activity);
        let source = json!({"class_uid":4009,"activity_id":activity,"email":{"from":"alice@example.test","message_uid":"message-1","from_mailbox":"alice@example.test","from_mailboxes":["z@example.test","alice@example.test","z@example.test"]}});
        let target = Some("/email/ecspect/from_mailboxes");
        let mut expected = ctx.clone();
        expected["email"]["ecspect"]["from_mailboxes"]["values"] =
            source["email"]["from_mailboxes"].clone();
        assert_eq!(
            project(&plan, &source, &ctx, target)?,
            Some(expected.clone())
        );
        assert_eq!(
            project(&plan, &source, &expected, target)?,
            Some(expected.clone())
        );
        let mut absent = source.clone();
        absent["email"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture".into()))?
            .remove("from_mailboxes");
        let mut no_wrapper = ctx.clone();
        no_wrapper["email"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture".into()))?
            .remove("ecspect");
        assert_eq!(
            project(&plan, &absent, &no_wrapper, None)?,
            Some(no_wrapper.clone())
        );
        assert!(project(&plan, &absent, &expected, target)?.is_none());
        let mut no_member = source.clone();
        no_member["email"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture".into()))?
            .remove("from_mailbox");
        assert_eq!(
            project(&plan, &no_member, &ctx, target)?,
            Some(expected.clone())
        );
        no_member["email"]["from_mailboxes"] = json!([]);
        let mut empty = ctx.clone();
        empty["email"]["ecspect"]["from_mailboxes"]["values"] = json!([]);
        assert_eq!(project(&plan, &no_member, &ctx, target)?, Some(empty));
        for value in [
            Value::Null,
            json!("alice@example.test"),
            json!([null]),
            json!([5]),
            json!([[]]),
            json!([{}]),
            json!([]),
            json!(["other@example.test"]),
            json!(["Alice <alice@example.test>"]),
            json!([""]),
        ] {
            let mut bad = source.clone();
            bad["email"]["from_mailboxes"] = value;
            assert!(project(&plan, &bad, &ctx, target)?.is_none());
        }
        for value in [
            Value::Null,
            json!(false),
            json!([]),
            json!("other@example.test"),
        ] {
            let mut bad = source.clone();
            bad["email"]["from_mailbox"] = value;
            assert!(project(&plan, &bad, &ctx, target)?.is_none());
        }
        let mut bad = absent.clone();
        bad["email"]["from_mailbox"] = Value::Null;
        assert!(project(&plan, &bad, &no_wrapper, None)?.is_none());
        for value in [Value::Null, json!(""), json!("   ")] {
            let mut bad = source.clone();
            bad["email"]["message_uid"] = value.clone();
            let mut same = ctx.clone();
            same["email"]["message_id"] = value;
            assert!(project(&plan, &bad, &same, target)?.is_none());
        }
        let mut bad = source.clone();
        bad["email"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture".into()))?
            .remove("from");
        assert!(project(&plan, &bad, &ctx, target)?.is_none());
        let mut other_source = source.clone();
        other_source["email"]["message_uid"] = json!("other");
        let mut other_context = ctx.clone();
        other_context["email"]["message_id"] = json!("other");
        let mut other_expected = expected.clone();
        other_expected["email"]["message_id"] = json!("other");
        assert_eq!(
            project(&plan, &other_source, &other_context, target)?,
            Some(other_expected)
        );
        for value in ["Alice <alice@example.test>", ""] {
            let mut lexical = source.clone();
            lexical["email"]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("fixture".into()))?
                .remove("from_mailbox");
            lexical["email"]["from_mailboxes"] = json!([value]);
            let (candidate, refusal) = project_report(&plan, &lexical, &ctx, target)?;
            assert!(candidate.is_none());
            assert!(matches!(
                refusal,
                Some(ecspect_core::conversion::Refusal::TargetInvalid)
            ));
        }
        let mut no_presence = absent.clone();
        no_presence["email"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture".into()))?
            .remove("from");
        let (candidate, refusal) = project_report(&plan, &no_presence, &no_wrapper, None)?;
        assert!(candidate.is_none());
        assert!(matches!(
            refusal,
            Some(ecspect_core::conversion::Refusal::SourceValue)
        ));
        let mut conflict = expected.clone();
        conflict["email"]["ecspect"]["from_mailboxes"]["values"] =
            json!(["alice@example.test", "z@example.test", "z@example.test"]);
        assert!(project(&plan, &source, &conflict, target)?.is_none());
        let mut wrong = ctx.clone();
        wrong["email"]["message_id"] = json!("wrong-message");
        assert!(project(&plan, &source, &wrong, target)?.is_none());
        let mut multiple = ctx.clone();
        let mut other = ctx["email"].clone();
        other["message_id"] = json!("another-message");
        other
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture".into()))?
            .remove("ecspect");
        multiple["email"] = json!([other, ctx["email"].clone()]);
        multiple["ecspect"]["target"]["email_source"]["message_uid_ref"] =
            json!("/email/1/message_id");
        multiple["ecspect"]["target"]["email_source"]["from_ref"] =
            json!("/email/1/from/address/0");
        // Two untagged primary messages violate the native occurrence limit.
        let (candidate, refusal) = project_report(
            &plan,
            &source,
            &multiple,
            Some("/email/1/ecspect/from_mailboxes"),
        )?;
        assert!(candidate.is_none());
        assert!(matches!(
            refusal,
            Some(ecspect_core::conversion::Refusal::TargetInvalid)
        ));
        // A separate embedded message needs its declared role and owner context.
        multiple["email"][0]["ecspect"] = json!({"context":{"role":"source_email"},
            "source":{"context":"osint","parent_ref":"/threat/indicator",
                "from_ref":"/email/0/from/address/0"}});
        multiple["threat"] = json!({"indicator":{"type":"email-addr",
            "email":{"address":"other@example.test"}}});
        let (candidate, refusal) = project_report(
            &plan,
            &source,
            &multiple,
            Some("/email/1/ecspect/from_mailboxes"),
        )?;
        assert!(candidate.is_none());
        assert!(matches!(
            refusal,
            Some(ecspect_core::conversion::Refusal::TargetInvalid)
        ));
        // Embedded occurrences must also be reachable from their owning indicator.
        multiple["threat"]["indicator"]["ecspect"] = json!({"indicator":{
            "email_ref":"/email/0/ecspect/source"}});
        let mut wanted = multiple.clone();
        wanted["email"][1]["ecspect"]["from_mailboxes"]["values"] =
            source["email"]["from_mailboxes"].clone();
        assert_eq!(
            project(
                &plan,
                &source,
                &multiple,
                Some("/email/1/ecspect/from_mailboxes")
            )?,
            Some(wanted)
        );
        println!(
            "from_mailboxes activity={activity}: membership, absence, order, replay, lexical refusal and distinct messages checked"
        );
    }
    Ok(())
}
