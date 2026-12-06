//! Common WHOIS enrichment must preserve the native process event context.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};

#[test]
fn process_routes_preserve_native_action_and_process_while_adding_whois() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut declaration = ecspect_core::evaluate(
        &root.join("correspondences/native/process_activity_count.ncl"),
        None,
    )?;
    declaration["id"] = json!("ocsf.process_activity.whois");
    declaration["rules"] = json!([]);
    let records: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/fresh-declaration.json"
    ))?;
    declaration["fresh_records"] = json!({"id":"whois","meaning":"Preserve WHOIS contact owners without changing the independently classified process event.","records":records});
    let expression = format!(
        "std.deserialize 'Json {}",
        serde_json::to_string(&serde_json::to_string(&declaration)?)?
    );
    let plan = ConversionPlan::compile(&Catalogue::load(&root)?, expression.as_bytes()).map_err(
        |error| Error::Invalid(format!("process WHOIS native preparation failed: {error}")),
    )?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    for (activity, action) in [
        (1, "create"),
        (2, "terminate"),
        (3, "handle_open"),
        (4, "inject"),
        (5, "user_id_change"),
        (0, "vendor-unknown"),
        (99, "vendor-other"),
    ] {
        let source = json!({"class_uid":1007,"activity_id":activity,"osint":[{"type_id":2,"value":"domain.test","whois":{"domain":"domain.test","domain_contacts":[{"type_id":1,"location":{"country":"FR","desc":"Reported site","is_on_premises":false}}]}}]});
        let mut context = json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"event","action":action,"dataset":"qualification.process.whois"},"process":{"pid":9007199254740993_i64}});
        if activity == 0 || activity == 99 {
            context["ecspect"] = json!({"normalization":{"unmapped":[{"source_field":"activity_id","reason":"unknown_value","source_value":activity.to_string()}]}});
        } else {
            context["ecspect"] = json!({"class":"process","activity":action});
        }
        let raw = serde_json::to_vec(&source)?;
        let ctx = serde_json::to_vec(&context)?;
        let preconditions = FreshRecordPreconditions {
            source_sha256: hash(&raw),
            context_sha256: hash(&ctx),
        };
        let out = plan.project_with_evidence(&raw, &ctx, &BTreeMap::new(), Some(&preconditions))?;
        let candidate: Value =
            serde_json::from_str(out.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!("process WHOIS refused: {:?}", out.report.refusal))
            })?)?;
        assert_eq!(candidate["event"], context["event"]);
        assert_eq!(candidate["process"], context["process"]);
        assert_eq!(candidate["ecspect"]["class"], context["ecspect"]["class"]);
        assert_eq!(
            candidate["ecspect"]["activity"],
            context["ecspect"]["activity"]
        );
        assert_eq!(candidate["threat"]["indicator"][0]["name"], "domain.test");
        assert_eq!(candidate["entity"]["target"][0]["name"], "domain.test");
        assert_eq!(
            candidate["entity"]["target"][1]["ecspect"]["domain_contact"]["geo"]["name"],
            "Reported site"
        );
        assert_eq!(
            candidate["entity"]["target"][1]["ecspect"]["location"]["is_on_premises"],
            false
        );
        assert_eq!(
            candidate["event"]["ecspect"]["aggregation"],
            Value::Null,
            "context profile must not fabricate a count"
        );
        let mut bad = source.clone();
        bad["osint"][0]["whois"]["domain_contacts"][0]["location"]["is_on_premises"] =
            json!("false");
        let bad = serde_json::to_vec(&bad)?;
        let guards = FreshRecordPreconditions {
            source_sha256: hash(&bad),
            context_sha256: hash(&ctx),
        };
        assert!(
            plan.project_with_evidence(&bad, &ctx, &BTreeMap::new(), Some(&guards))?
                .candidate
                .is_none()
        );
    }
    Ok(())
}
