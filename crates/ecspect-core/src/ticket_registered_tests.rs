//! Independent full-event expectations for every registered ticket class/activity.
use crate::{Error, catalogue::Catalogue, conversion::registry};
use serde_json::{Value, json};
fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
const CLASSES: [(&str, u64); 7] = [
    ("vulnerability_finding", 2002),
    ("compliance_finding", 2003),
    ("detection_finding", 2004),
    ("incident_finding", 2005),
    ("data_security_finding", 2006),
    ("application_security_posture_finding", 2007),
    ("iam_analysis_finding", 2008),
];
fn context(v: &mut Value, class: &str, activity: u64) -> Result<(), Error> {
    v["entity"]["sub_type"] = json!(class);
    v["event"]["ecspect"]["finding_context"]["source_family"] =
        json!(if class == "incident_finding" {
            "incident"
        } else {
            "primary"
        });
    if let Some(name) = match activity {
        1 => Some("open"),
        2 => Some("update"),
        3 => Some("close"),
        4 => Some("suppress"),
        _ => None,
    } {
        v["ecspect"]["activity"] = json!(name);
    } else {
        let c = v["ecspect"]
            .as_object_mut()
            .ok_or_else(|| invalid("classification"))?;
        c.remove("class");
        c.remove("activity");
        v["event"]["action"] = json!("vendor ticket action");
    }
    Ok(())
}
#[test]
fn registered_ticket_classes_preserve_occurrences_and_refuse_foreign_context() -> Result<(), Error>
{
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let ids: Vec<_> = CLASSES
        .iter()
        .map(|(c, _)| format!("ocsf.{c}.tickets"))
        .collect();
    let raw: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/tickets/source.json"
    ))?;
    let base: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/tickets/context.json"
    ))?;
    let golden: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/tickets/expected.json"
    ))?;
    let mut checked = 0;
    for batch in ids.chunks(4) {
        let names: Vec<_> = batch.iter().map(String::as_str).collect();
        eprintln!("PREPARE {names:?}");
        let plans = registry::load_many(&catalogue, &names)?;
        for plan in plans {
            let (class, uid) = CLASSES
                .iter()
                .find(|(c, _)| plan.identity().id == format!("ocsf.{c}.tickets"))
                .ok_or_else(|| invalid("class identity"))?;
            for field in [
                "uid",
                "title",
                "src_url",
                "status_details",
                "status_id",
                "status",
                "type_id",
                "type",
            ] {
                for root in ["ticket", "tickets"] {
                    assert!(
                        plan.source_descriptions()
                            .contains_key(&format!("{root}.{field}")),
                        "{root}.{field}"
                    );
                }
            }
            let activities = if *class == "data_security_finding" {
                vec![1, 2, 3, 4, 0, 99]
            } else {
                vec![1, 2, 3, 0, 99]
            };
            for activity in activities {
                let mut source = raw.clone();
                source["class_uid"] = json!(uid);
                source["activity_id"] = json!(activity);
                let mut supplied = base.clone();
                context(&mut supplied, class, activity)?;
                let mut expected = golden.clone();
                context(&mut expected, class, activity)?;
                let bytes = serde_json::to_vec(&source)?;
                let ctx = serde_json::to_vec(&supplied)?;
                let result = plan.project(&bytes, &ctx)?;
                assert_eq!(result.original, bytes);
                assert_eq!(result.context, ctx);
                let candidate = result.candidate.as_deref().ok_or_else(|| {
                    invalid(format!("{class}/{activity}: {:?}", result.report.refusal))
                })?;
                assert_eq!(
                    serde_json::from_str::<Value>(candidate)?,
                    expected,
                    "{class}/{activity}"
                );
                assert!(
                    result
                        .report
                        .target_validation
                        .as_ref()
                        .is_some_and(|v| v.structure_valid())
                );
                assert!(!result.report.complete_source_conversion);
                assert_eq!(result.report.source_owned_groups.len(), 1);
                let group = serde_json::to_value(&result.report.source_owned_groups[0])?;
                assert!(group.get("evaluated_source_reference_sha256").is_none());
                assert_eq!(group["roots"][0]["records"], 1);
                assert_eq!(group["roots"][1]["records"], 2);
                for field in ["ticket", "tickets"] {
                    assert!(
                        !result
                            .report
                            .unconverted_source_attributes
                            .iter()
                            .any(|v| v == field),
                        "converted root {field} still reported unconverted"
                    );
                }
                assert_eq!(
                    plan.project(&bytes, candidate.as_bytes())?
                        .candidate
                        .as_deref(),
                    Some(candidate)
                );
                // Independent context is required on known and unknown activities.
                for (path, value) in [
                    ("/entity/sub_type", json!("foreign_finding")),
                    (
                        "/event/ecspect/finding_context/source_family",
                        json!(if *class == "incident_finding" {
                            "primary"
                        } else {
                            "incident"
                        }),
                    ),
                    ("/ecspect/class", json!("network_activity")),
                ] {
                    let mut c = supplied.clone();
                    let (parent, key) = path.rsplit_once('/').ok_or_else(|| invalid("path"))?;
                    c.pointer_mut(parent)
                        .ok_or_else(|| invalid("context parent"))?[key] = value;
                    let cb = serde_json::to_vec(&c)?;
                    let refused = plan.project(&bytes, &cb)?;
                    assert!(refused.candidate.is_none(), "{class}/{activity}: {path}");
                    assert_eq!(refused.context, cb);
                }
                for (field, value) in [
                    ("class_uid", json!(9999)),
                    ("activity_id", json!(88)),
                    ("ticket", Value::Null),
                    ("tickets", json!({})),
                ] {
                    let mut s = source.clone();
                    s[field] = value;
                    let sb = serde_json::to_vec(&s)?;
                    let refused = plan.project(&sb, &ctx)?;
                    assert!(refused.candidate.is_none());
                    assert_eq!(refused.original, sb);
                }
                let mut late = source.clone();
                late["tickets"][1]["status_id"] = json!(99);
                late["tickets"][1]
                    .as_object_mut()
                    .ok_or_else(|| invalid("ticket"))?
                    .remove("status");
                assert!(
                    plan.project(&serde_json::to_vec(&late)?, &ctx)?
                        .candidate
                        .is_none()
                );
                let mut absent = source.clone();
                let object = absent.as_object_mut().ok_or_else(|| invalid("source"))?;
                object.remove("ticket");
                object.remove("tickets");
                let absent_bytes = serde_json::to_vec(&absent)?;
                let absent_result = plan.project(&absent_bytes, &ctx)?;
                assert_eq!(
                    serde_json::from_str::<Value>(
                        &absent_result
                            .candidate
                            .ok_or_else(|| invalid("absent roots"))?
                    )?,
                    supplied
                );
                assert!(!absent_result.report.source_owned_groups[0].present);
                let mut alias = expected.clone();
                alias["event"]["ecspect"]["finding_context"]["ticket_refs"] = json!([
                    "/event/ecspect/ticket_observation/0",
                    "/event/ecspect/ticket_observation/1"
                ]);
                assert!(
                    plan.project(&bytes, &serde_json::to_vec(&alias)?)?
                        .candidate
                        .is_none()
                );
                checked += 1;
                eprintln!("PASS {class} {activity}");
            }
        }
    }
    assert_eq!(checked, 36);
    Ok(())
}
