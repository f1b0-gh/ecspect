#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, Refusal},
};
use serde_json::{Value, json};
use std::path::PathBuf;

#[test]
fn email_protocol_preserves_source_observation_across_activity_routes() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.email_activity.communications_protocol")?;
    for (id, activity) in [
        (1, Some("send")),
        (2, Some("receive")),
        (3, Some("scan")),
        (4, Some("trace")),
        (5, Some("relay")),
        (0, None),
        (99, None),
    ] {
        let mut original = json!({
            "@timestamp":"2026-01-01T00:00:00Z",
            "event":{"kind":"event","dataset":"qualification.email","sequence":9007199254740993u64},
        });
        if let Some(activity) = activity {
            original["ecspect"] = json!({"class":"email","activity":activity,
                "target":{"email_source":{"source_class":"message"}}});
            original["event"]["category"] = json!(["email"]);
            original["email"] = json!({"subject":"independent message subject"});
        } else {
            original["ecspect"] = json!({"normalization":{"unmapped":[{
                "source_field":"activity_id","reason":if id == 0 { "unknown_value" } else { "unsupported" }
            }]}});
            original["event"]["action"] = json!("provider mail action");
        }
        let context = serde_json::to_vec(&original)?;
        let fields = |mut body: Value| {
            body["class_uid"] = json!(4009);
            body["activity_id"] = json!(id);
            serde_json::to_vec(&body)
        };
        for (supplied, target) in [
            (None, None),
            (Some("SMTP"), Some("smtp")),
            (Some("IMAP"), Some("imap")),
            (Some("POP3"), Some("pop3")),
        ] {
            let raw =
                fields(supplied.map_or_else(|| json!({}), |text| json!({"protocol_name":text})))?;
            let projected = plan.project(&raw, &context)?;
            let candidate = projected.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!(
                    "Email protocol activity {id}: {:?}",
                    projected.report
                ))
            })?;
            let mut expected = original.clone();
            if let Some(target) = target {
                expected["network"]["protocol"] = json!(target);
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
            let raw = fields(json!({"protocol_name":malformed}))?;
            let rejected = plan.project(&raw, &context)?;
            assert!(matches!(
                rejected.report.refusal,
                Some(Refusal::SourceValue)
            ));
            assert!(rejected.candidate.is_none());
            assert_eq!(rejected.original, raw);
        }
        let mut conflicting = original;
        conflicting["network"]["protocol"] = json!("smtp");
        let context = serde_json::to_vec(&conflicting)?;
        let raw = fields(json!({"protocol_name":"IMAP"}))?;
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
