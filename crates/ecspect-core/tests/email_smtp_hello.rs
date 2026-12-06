#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, Refusal},
};
use serde_json::{Value, json};
use std::path::PathBuf;

fn context(activity: u64) -> Value {
    let mut v = json!({"@timestamp":"2026-11-26T00:00:00Z", "message":"Unchanged vendor log",
        "event":{"kind":"event","dataset":"qualification.smtp_hello","action":"vendor.mail",
            "sequence":9007199254740993_i64,
            "ecspect":{"source_schema":{"classification":{"schema_class":"email_activity"}}}},
        "email":{"subject":"Unchanged subject","message_id":"message-1","from":{"address":["alice@example.test"]}},
        "ecspect":{"target":{"email_source":{"source_class":"message",
            "message_uid_ref":"/email/message_id","from_ref":"/email/from/address/0","direction_unmapped_code":0}}}});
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

#[test]
fn smtp_greeting_is_verbatim_and_requires_the_message_source_owner() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.email_activity.smtp_hello")?;
    for id in [1, 2, 3, 4, 5, 0, 99] {
        let original = context(id);
        let context = serde_json::to_vec(&original)?;
        let fields = |mut body: Value| {
            body["class_uid"] = json!(4009);
            body["activity_id"] = json!(id);
            serde_json::to_vec(&body)
        };
        for (supplied, target) in [
            (None, None),
            (Some("EXAMPLE.test"), Some("EXAMPLE.test")),
            (Some("[192.0.2.3]"), Some("[192.0.2.3]")),
            (Some(""), Some("")),
        ] {
            let raw =
                fields(supplied.map_or_else(|| json!({}), |text| json!({"smtp_hello":text})))?;
            let projected = plan.project(&raw, &context)?;
            let candidate = projected.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!(
                    "SMTP greeting activity {id}: {:?}",
                    projected.report
                ))
            })?;
            let mut expected = original.clone();
            if let Some(target) = target {
                expected["ecspect"]["target"]["email_source"]["smtp_hello"] = json!(target);
            }
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(projected.original, raw);
            assert_eq!(projected.context, context);
            assert_eq!(
                plan.project(&raw, candidate.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(candidate)
            );
        }
        for malformed in [Value::Null, json!(25), json!(["SMTP"])] {
            let raw = fields(json!({"smtp_hello":malformed}))?;
            let rejected = plan.project(&raw, &context)?;
            assert!(matches!(
                rejected.report.refusal,
                Some(Refusal::SourceValue)
            ));
            assert!(rejected.candidate.is_none());
            assert_eq!(rejected.original, raw);
        }
        let raw = fields(json!({"smtp_hello":"example.test"}))?;
        let mut wrong_owner = original.clone();
        wrong_owner["ecspect"]["target"]["email_source"]["source_class"] = json!("url");
        let wrong = serde_json::to_vec(&wrong_owner)?;
        assert!(plan.project(&raw, &wrong)?.candidate.is_none());
        let mut conflicting = original;
        conflicting["ecspect"]["target"]["email_source"]["smtp_hello"] = json!("OTHER.test");
        let context = serde_json::to_vec(&conflicting)?;
        let raw = fields(json!({"smtp_hello":"example.test"}))?;
        let rejected = plan.project(&raw, &context)?;
        assert!(matches!(
            rejected.report.refusal,
            Some(Refusal::TargetConflict)
        ));
        assert!(rejected.candidate.is_none());
        assert_eq!(rejected.context, context);
    }
    Ok(())
}
