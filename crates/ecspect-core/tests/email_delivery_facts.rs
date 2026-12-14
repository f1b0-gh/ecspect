#![forbid(unsafe_code)]
use ecspect_core::{catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{error::Error, path::PathBuf};

#[test]
fn email_transport_facts_preserve_the_reported_values_and_message_context()
-> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.email_activity.delivery_facts")?;
    let meaningful = json!({"command":" EHLO example.test ","banner":"220 example.test\r\n",
                             "attempt":2,"message_trace_uid":"0007-é"});
    let mut accepted = 0;
    for (id, name) in [
        (1, "send"),
        (2, "receive"),
        (3, "scan"),
        (4, "trace"),
        (5, "relay"),
        (0, "unknown_value"),
        (99, "unsupported"),
    ] {
        let mut context = json!({"@timestamp":"2026-01-01T00:00:00.000Z",
            "event":{"kind":"event","dataset":"qualification.email","sequence":9007199254740993u64}});
        if (1..=5).contains(&id) {
            context["ecspect"] = json!({"class":"email","activity":name,"target":{"email_source":{"source_class":"message"}}});
            context["event"]["category"] = json!(["email"]);
            context["email"] = json!({"subject":"independently observed subject"});
        } else {
            context["ecspect"] = json!({"normalization":{"unmapped":[{"source_field":"activity_id","reason":name}]}});
            context["event"]["action"] = json!("provider mail action");
        }
        let raw_context = serde_json::to_vec(&context)?;
        let raw = |mut fields: Value| {
            fields["class_uid"] = json!(4009);
            fields["activity_id"] = json!(id);
            serde_json::to_vec(&fields)
        };
        for fields in [
            json!({}),
            json!({"attempt":0}),
            json!({"command":"","banner":"","message_trace_uid":""}),
            meaningful.clone(),
        ] {
            let source = raw(fields.clone())?;
            let result = plan.project(&source, &raw_context)?;
            let candidate = result.candidate.as_deref().ok_or_else(|| {
                format!(
                    "{id}: {:?}, target {:?}",
                    result.report.refusal, result.report.target_validation
                )
            })?;
            let mut expected = context.clone();
            if fields != json!({}) {
                expected["event"]["ecspect"] = json!({"email_delivery":fields});
            }
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, source);
            assert_eq!(result.context, raw_context);
            assert!(
                result
                    .report
                    .target_validation
                    .as_ref()
                    .is_some_and(|r| r.structure_valid())
            );
            assert_eq!(
                plan.project(&source, candidate.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(candidate)
            );
            accepted += 1;
        }
        for (fields, conflict) in [
            (json!({"command":null}), false),
            (json!({"banner":true}), false),
            (json!({"message_trace_uid":[]}), false),
            (json!({"attempt":-1,"command":"EHLO"}), false),
            (json!({"attempt":1.25}), false),
            (json!({"attempt":9223372036854775808u64}), false),
            (meaningful.clone(), true),
        ] {
            let source = raw(fields)?;
            let mut supplied = context.clone();
            if conflict {
                supplied["event"]["ecspect"] = json!({"email_delivery":{"attempt":3}});
            }
            let supplied = serde_json::to_vec(&supplied)?;
            let result = plan.project(&source, &supplied)?;
            assert!(result.candidate.is_none());
            assert_eq!(result.original, source);
            assert_eq!(result.context, supplied);
            assert_eq!(
                serde_json::to_value(result.report.refusal)?,
                if conflict {
                    "target_conflict"
                } else {
                    "source_value"
                }
            );
        }
    }
    assert_eq!(accepted, 28);
    Ok(())
}
