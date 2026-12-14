//! Registered fresh construction composes with ordinary projection and guarded retries.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};
fn guard(source: &[u8], context: &[u8]) -> FreshRecordPreconditions {
    let h = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|v| format!("{v:02x}"))
            .collect()
    };
    FreshRecordPreconditions {
        source_sha256: h(source),
        context_sha256: h(context),
    }
}
#[test]
fn registered_fresh_whois_requires_original_guards_and_preserves_parent_ownership()
-> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(
        &catalogue,
        "ocsf.osint_inventory_info.whois.osint_inventory",
    )?;
    let source = serde_json::to_vec(&json!({"class_uid":5021,"activity_id":1,"osint":[
       {"type_id":2,"value":"a.test","whois":{"domain":"a.test","autonomous_system":{"number":64512},"domain_contacts":[{"type_id":1,"location":{"country":"FR","lat":48,"long":2}}]}},
       {"type_id":2,"value":"a.test","uid":"id-2","whois":{"domain":"a.test"}}
    ]}))?;
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"}}),
    )?;
    assert!(plan.project(&source, &context)?.candidate.is_none());
    let request = guard(&source, &context);
    let projected =
        plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&request))?;
    let text = projected.candidate.as_ref().ok_or_else(|| {
        Error::Invalid(format!(
            "fresh registry refused: {:?}",
            projected.report.refusal
        ))
    })?;
    let v: Value = serde_json::from_str(text)?;
    assert_eq!(v["threat"]["indicator"][1]["id"], json!(["id-2"]));
    assert!(v["threat"]["indicator"][0].get("id").is_none());
    assert_eq!(
        v["ecspect"]["target"]["indicator_whois_link"][1]["indicator_ref"],
        "/threat/indicator/1"
    );
    let effects = projected
        .report
        .fresh_records
        .as_ref()
        .ok_or_else(|| Error::Invalid("fresh effects missing".into()))?;
    assert_eq!(effects.roots.len(), 2);
    assert_eq!(effects.roots[1].source, "/osint/1");
    assert!(!projected.report.complete_source_conversion);
    assert!(
        plan.project_with_evidence(&source, text.as_bytes(), &BTreeMap::new(), Some(&request))?
            .candidate
            .is_none()
    );
    let repeated =
        plan.project_with_evidence(&source, &context, &BTreeMap::new(), Some(&request))?;
    assert_eq!(repeated.candidate, projected.candidate);
    let mut bad: Value = serde_json::from_slice(&source)?;
    bad["osint"][1]["whois"]["created_time"] = json!("bad late value");
    let bad = serde_json::to_vec(&bad)?;
    assert!(
        plan.project_with_evidence(
            &bad,
            &context,
            &BTreeMap::new(),
            Some(&guard(&bad, &context))
        )?
        .candidate
        .is_none()
    );
    for activity in [0, 99] {
        let raw = serde_json::to_vec(
            &json!({"class_uid":5021,"activity_id":activity,"osint":[{"type_id":2,"value":"fallback.test","whois":{"domain":"fallback.test"}}]}),
        )?;
        let unknown = serde_json::to_vec(
            &json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"event","action":"reported-unknown","dataset":"qualification.whois"},"ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id","reason":"unknown_value","source_value":activity.to_string()}]}}}),
        )?;
        let out = plan.project_with_evidence(
            &raw,
            &unknown,
            &BTreeMap::new(),
            Some(&guard(&raw, &unknown)),
        )?;
        let value: Value = serde_json::from_str(out.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!("fallback {activity}: {:?}", out.report.refusal))
        })?)?;
        assert_eq!(value["event"]["action"], "reported-unknown");
        assert_eq!(value["threat"]["indicator"][0]["name"], "fallback.test");
    }
    let base = json!({"format_version":1,"id":"qualification.fresh_writers","source":plan.identity().source,"routes":plan.routes(),"rules":[],"fresh_records":plan.fresh_records()});
    for (field, target, expected) in [
        (
            "osint",
            "event.ecspect.original.size",
            "fresh root overlaps",
        ),
        ("raw_data_size", "threat.indicator.id", "target overlaps"),
    ] {
        let mut wrong = base.clone();
        wrong["rules"] = json!([{"operation":"identity_byte_count","source_field":field,"target_path":target,"target_object":"objects/extensions/original_event","meaning":"independently reported bytes"}]);
        let error = match ConversionPlan::compile(&catalogue, nickel(&wrong)?.as_bytes()) {
            Ok(_) => return Err(Error::Invalid("overlapping writer admitted".into())),
            Err(e) => e,
        };
        assert!(
            error.to_string().contains(expected),
            "unexpected refusal: {error}"
        );
    }
    let mut composed = base.clone();
    composed["rules"] = json!([{"operation":"identity_byte_count","source_field":"raw_data_size","target_path":"event.ecspect.original.size","target_object":"objects/extensions/original_event","meaning":"Original reported byte count"}]);
    let composed = ConversionPlan::compile(&catalogue, nickel(&composed)?.as_bytes())?;
    let mut sized: Value = serde_json::from_slice(&source)?;
    sized["raw_data_size"] = json!(9007199254740993_u64);
    let sized = serde_json::to_vec(&sized)?;
    let out = composed.project_with_evidence(
        &sized,
        &context,
        &BTreeMap::new(),
        Some(&guard(&sized, &context)),
    )?;
    let value: Value = serde_json::from_str(
        out.candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("composed fresh: {:?}", out.report.refusal)))?,
    )?;
    assert_eq!(
        value["event"]["ecspect"]["original"]["size"],
        9007199254740993_u64
    );
    assert_eq!(
        value["threat"]["indicator"].as_array().map(Vec::len),
        Some(2)
    );
    let mut null = base;
    null["fresh_records"] = Value::Null;
    assert!(ConversionPlan::compile(&catalogue, nickel(&null)?.as_bytes()).is_err());
    Ok(())
}

fn nickel(value: &Value) -> Result<String, Error> {
    match value {
        Value::Object(fields) => Ok(format!(
            "{{{}}}",
            fields
                .iter()
                .map(|(k, v)| Ok(format!("{}={}", serde_json::to_string(k)?, nickel(v)?)))
                .collect::<Result<Vec<_>, Error>>()?
                .join(",")
        )),
        Value::Array(values) => Ok(format!(
            "[{}]",
            values
                .iter()
                .map(nickel)
                .collect::<Result<Vec<_>, _>>()?
                .join(",")
        )),
        _ => Ok(serde_json::to_string(value)?),
    }
}
