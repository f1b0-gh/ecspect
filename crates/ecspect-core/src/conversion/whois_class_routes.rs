//! A shared WHOIS projection must preserve every independently classified context.
use super::{ConversionPlan, FreshRecordPreconditions, Projection, registry};
use crate::{Error, catalogue::Catalogue};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, path::PathBuf, process::Command};

#[path = "whois_worker.rs"]
mod worker;

const WORKER_INDEX: &str = "ECSPECT_WHOIS_CLASS_WORKER";
const MATRIX_TEST: &str = "conversion::whois_class_routes::registered_whois_preserves_all_retained_class_contexts_and_refuses_late_corruption";

fn guards(raw: &[u8], context: &[u8]) -> FreshRecordPreconditions {
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    FreshRecordPreconditions {
        source_sha256: hash(raw),
        context_sha256: hash(context),
    }
}

fn project<'p, 'd>(
    plan: &'p ConversionPlan,
    raw: &'d [u8],
    context: &'d [u8],
    guard: &FreshRecordPreconditions,
) -> Result<Projection<'p, 'd>, Error> {
    plan.project_with_evidence(raw, context, &BTreeMap::new(), Some(guard))
}

// Only the expected append position depends on the independent input context.
// No plan, projection result or production construction helper supplies expectations.
fn expected(context: &Value) -> Result<Value, Error> {
    let mut want = context.clone();
    let indicators = context
        .pointer("/threat/indicator")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let targets = context
        .pointer("/entity/target")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let (i, t) = (indicators.len(), targets.len());
    let mut all_indicators = indicators;
    all_indicators.extend(std::iter::repeat_n(
        json!({"name":"same.test","type":"domain-name"}),
        2,
    ));
    want["threat"]["indicator"] = json!(all_indicators);
    let mut all_targets = targets;
    // Each fresh source root appends its WHOIS and descendants before the next root.
    all_targets.extend([
        json!({"ecspect":{"context":{"role":"whois"},"whois":{"contacts_reported":true,"as":{"number":9007199254740993_i64}}}}),
        json!({"sub_type":"registrant","ecspect":{"context":{"role":"domain_contact"},"domain_contact":{"geo":{"country_iso_code":"FR","name":"Reported site"}},"location":{"geohash":"source-geohash","is_on_premises":false}}}),
        json!({"ecspect":{"context":{"role":"whois"},"whois":{"contacts_reported":true,"as":{"number":9007199254740993_i64}}}}),
        json!({"sub_type":"registrant","ecspect":{"context":{"role":"domain_contact"},"domain_contact":{"geo":{"country_iso_code":"FR","name":"Reported site"}},"location":{"geohash":"source-geohash","is_on_premises":false}}}),
    ]);
    want["entity"]["target"] = json!(all_targets);
    for path in ["indicator_whois_link", "whois_contact_link"] {
        if context["ecspect"]["target"].get(path).is_some() {
            return Err(Error::Invalid(
                "independent fixture unexpectedly contains WHOIS links".into(),
            ));
        }
    }
    want["ecspect"]["target"]["indicator_whois_link"] = json!([
        {"indicator_ref":format!("/threat/indicator/{i}"),"whois_ref":format!("/entity/target/{t}")},
        {"indicator_ref":format!("/threat/indicator/{}",i+1),"whois_ref":format!("/entity/target/{}",t+2)}
    ]);
    want["ecspect"]["target"]["whois_contact_link"] = json!([
        {"whois_ref":format!("/entity/target/{t}"),"contact_ref":format!("/entity/target/{}",t+1)},
        {"whois_ref":format!("/entity/target/{}",t+2),"contact_ref":format!("/entity/target/{}",t+3)}
    ]);
    Ok(want)
}

#[test]
fn registered_whois_preserves_all_retained_class_contexts_and_refuses_late_corruption()
-> Result<(), Error> {
    let root = env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let fixtures: Value = serde_json::from_slice(include_bytes!(
        "../../../../fixtures/conversion/whois/class-contexts.json"
    ))?;
    let groups = fixtures["groups"]
        .as_array()
        .ok_or_else(|| Error::Invalid("class contexts missing".into()))?;
    assert_eq!(groups.len(), 90);
    // The process boundary also releases allocator/Nickel retention between batches.
    // Reusing a single process reached >8 GiB RSS and was killed during the matrix.
    let worker_index = match env::var(WORKER_INDEX) {
        Ok(value) => Some(
            value
                .parse::<usize>()
                .map_err(|_| Error::Invalid("invalid WHOIS worker index".into()))?,
        ),
        Err(env::VarError::NotPresent) => None,
        Err(error) => return Err(Error::Invalid(error.to_string())),
    };
    let Some(index) = worker_index else {
        for index in 0..groups.len().div_ceil(4) {
            let output = Command::new(env::current_exe()?)
                .args([MATRIX_TEST, "--exact", "--nocapture", "--test-threads=1"])
                .env(WORKER_INDEX, index.to_string())
                .output()?;
            eprint!("{}", String::from_utf8_lossy(&output.stderr));
            if !worker::completed(
                output.status.success(),
                &output.stdout,
                &output.stderr,
                index,
            ) {
                return Err(Error::Invalid(format!(
                    "WHOIS worker {index} failed ({}): {}",
                    output.status,
                    String::from_utf8_lossy(&output.stdout)
                )));
            }
        }
        return Ok(());
    };
    let range = worker::batch_range(index, groups.len())
        .ok_or_else(|| Error::Invalid("WHOIS worker index outside matrix".into()))?;
    let contexts = |slice: &[Value]| -> Result<usize, Error> {
        slice
            .iter()
            .map(|group| {
                group["cases"]
                    .as_array()
                    .map(Vec::len)
                    .ok_or_else(|| Error::Invalid("class activity contexts missing".into()))
            })
            .sum()
    };
    assert_eq!(contexts(groups)?, 628);
    let mut checked = contexts(&groups[..range.start])?;
    let end = contexts(&groups[..range.end])?;
    let catalogue = Catalogue::load(&root)?;
    for chunk in groups[range].chunks(4) {
        let ids = chunk
            .iter()
            .map(|g| {
                g["id"]
                    .as_str()
                    .ok_or_else(|| Error::Invalid("WHOIS identity missing".into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        eprintln!("preparing WHOIS contexts: {ids:?}");
        let plans = registry::load_many(&catalogue, &ids)?;
        assert_eq!(plans.len(), chunk.len());
        for (group, plan) in chunk.iter().zip(plans) {
            assert_eq!(
                serde_json::to_value(&plan.identity().source)?,
                group["source"]
            );
            let cases = group["cases"]
                .as_array()
                .ok_or_else(|| Error::Invalid("class activity contexts missing".into()))?;
            for case in cases {
                let owner = json!({"type_id":2,"value":"same.test","whois":{"autonomous_system":{"number":9007199254740993_i64},"domain_contacts":[{"type_id":1,"location":{"country":"FR","desc":"Reported site","geohash":"source-geohash","is_on_premises":false}}]}});
                let source = json!({"class_uid":group["source"]["class_uid"],"activity_id":case["activity"],"osint":[owner.clone(),owner]});
                let raw = serde_json::to_vec(&source)?;
                let context = serde_json::to_vec(&case["context"])?;
                let request = guards(&raw, &context);
                let result = project(&plan, &raw, &context, &request)?;
                let text = result.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!(
                        "{} activity {} refused: {:?}",
                        group["id"], case["activity"], result.report.refusal
                    ))
                })?;
                assert_eq!(
                    serde_json::from_str::<Value>(text)?,
                    expected(&case["context"])?,
                    "{} activity {}",
                    group["id"],
                    case["activity"]
                );
                assert_eq!(result.original, raw);
                assert_eq!(result.context, context);
                assert!(!result.report.complete_source_conversion);
                assert_eq!(
                    project(&plan, &raw, &context, &request)?.candidate,
                    result.candidate
                );
                assert!(
                    project(&plan, &raw, text.as_bytes(), &request)?
                        .candidate
                        .is_none()
                );
                assert!(plan.project(&raw, &context)?.candidate.is_none());
                let mut bad = source;
                bad["osint"][1]["whois"]["domain_contacts"][0]["location"]["is_on_premises"] =
                    json!("false");
                let bad = serde_json::to_vec(&bad)?;
                let refused = project(&plan, &bad, &context, &guards(&bad, &context))?;
                assert!(
                    refused.candidate.is_none(),
                    "late contact corruption admitted"
                );
                assert_eq!(refused.original, bad);
                assert_eq!(refused.context, context);
                checked += 1;
            }
            eprintln!(
                "WHOIS qualified {}: {} contexts, {checked} cumulative",
                group["id"],
                cases.len()
            );
        }
    }
    assert_eq!(checked, end);
    eprintln!("WHOIS worker complete {index}");
    Ok(())
}
