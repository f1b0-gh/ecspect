// Independent finding source contexts shared by projection regressions.
use serde_json::{Value, json};

pub fn context(class: &str, activity: u64) -> Value {
    let family = match class {
        "incident_finding" => "incident",
        "security_finding" => "legacy",
        _ => "primary",
    };
    let mut value = json!({
        "@timestamp":"2026-11-20T12:00:00Z",
        "entity":{"id":"independent-finding", "display_name":"Independent finding", "sub_type":class},
        "event":{"kind":"event", "dataset":"qualification.finding_impact",
            "action":"vendor.finding.observation", "outcome":"unknown", "sequence":9007199254740993_i64,
            "ecspect":{"finding_context":{"source_family":family}}}
    });
    match activity {
        1..=4 => {
            value["event"]["category"] = json!(["configuration"]);
            value["ecspect"] = json!({"class":"finding", "activity":match activity {
                1 => "open", 2 => "update", 3 => "close", _ => "suppress"
            }});
        }
        _ => {
            value["ecspect"] = json!({"normalization":{"unmapped":[{
                "source_field":"activity_id", "reason":"unknown_value", "source_value":activity.to_string()
            }]}})
        }
    }
    value
}
