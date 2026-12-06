//! Generated outputs preserve refusal receipts at intermediate resource limits.
#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::path::PathBuf;

fn nodes(value: &Value) -> usize {
    1 + match value {
        Value::Object(fields) => fields.values().map(nodes).sum::<usize>(),
        Value::Array(items) => items.iter().map(nodes).sum::<usize>(),
        _ => 0,
    }
}

#[test]
fn composed_value_groups_keep_output_limit_receipts_in_both_orders() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let ip: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-originating-ip/declaration.json"
    ))?;
    let addresses: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-addresses/declaration.json"
    ))?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-originating-ip/source.json"
    ))?;
    let raw = serde_json::to_vec(&source)?;
    for ip_first in [true, false] {
        let mut declaration = ip.clone();
        let mut groups = vec![
            ip["reference_value_groups"][0].clone(),
            addresses["reference_value_groups"][0].clone(),
        ];
        if !ip_first {
            groups.reverse();
        }
        declaration["reference_value_groups"] = json!(groups);
        let nickel = format!(
            "std.deserialize 'Json {}",
            serde_json::to_string(&serde_json::to_string(&declaration)?)?
        );
        let plan = ConversionPlan::compile(&catalogue, nickel.as_bytes())?;
        // One appended IP and one three-element role-reference array add five nodes.
        for (original_nodes, accepted) in [(65_531, true), (65_534, false)] {
            let mut context: Value = serde_json::from_str(include_str!(
                "../../../fixtures/conversion/email-originating-ip/context.json"
            ))?;
            context["opaque"] = json!([]);
            let padding = original_nodes - nodes(&context);
            context["opaque"] = json!(vec![Value::Null; padding]);
            assert_eq!(nodes(&context), original_nodes);
            let bytes = serde_json::to_vec(&context)?;
            ecspect_core::raw_document::RawDocument::parse(&bytes)?;
            let result = plan.project(&raw, &bytes);
            assert!(
                result.is_ok(),
                "ip_first={ip_first} original_nodes={original_nodes}: projection lost its refusal receipt"
            );
            let result = result?;
            assert_eq!(result.original, raw);
            assert_eq!(result.context, bytes);
            assert_eq!(result.candidate.is_some(), accepted);
            let report = serde_json::to_value(result.report)?;
            if accepted {
                assert!(report["refusal"].is_null(), "{report}");
                let candidate: Value = serde_json::from_str(
                    result
                        .candidate
                        .as_deref()
                        .ok_or_else(|| Error::Invalid("candidate absent".into()))?,
                )?;
                assert_eq!(nodes(&candidate), 65_536);
                assert_eq!(candidate["opaque"], context["opaque"]);
            } else {
                assert_eq!(report["refusal"], "output_limit");
                assert!(report["target_validation"].is_null());
                assert!(report["candidate_sha256"].is_null());
            }
        }
    }
    Ok(())
}
