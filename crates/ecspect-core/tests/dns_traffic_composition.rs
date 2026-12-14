//! A split DNS Traffic route must not prevent two independent facts composing.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan, evaluate};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};

#[test]
fn dns_size_and_owned_records_compose_in_both_orders() -> Result<(), Error> {
    let root = env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let catalogue = Catalogue::load(&root)?;
    let size = ConversionPlan::load(&catalogue, "ocsf.dns_activity.original_size")?;
    let owned = ConversionPlan::load(&catalogue, "ocsf.dns_activity.supplementary_records")?;
    let mut observations = Vec::new();
    let mut failures = Vec::new();
    for (activity, action) in [(1, "query"), (2, "response"), (6, "traffic")] {
        let raw = serde_json::to_vec(&json!({
            "class_uid":4003,"activity_id":activity,"raw_data_size":42,
            "authority":[{"rdata":"ns.test"}],
            "response_additional":{"records":[]}
        }))?;
        let base = json!({
            "@timestamp":"2026-11-20T12:00:00Z",
            "ecspect":{"class":"dns","activity":action},
            "event":{"category":["network"],"kind":"event","dataset":"qualification.dns.composition"},
            "network":{"protocol":"dns"},"source":{"ip":"192.0.2.20"}
        });
        let mut expected = base.clone();
        expected["event"]["ecspect"] = json!({
            "original":{"size":42},
            "dns":{"authority_refs":["/ecspect/target/dns_supplementary_record/0"],
                   "response_additional_ref":"/ecspect/target/dns_section/0"}
        });
        expected["ecspect"]["target"] = json!({
            "dns_supplementary_record":[{"section":"authority","data":"ns.test"}],
            "dns_section":[{"side":"response","record_refs":[]}]
        });
        for (order, first, second) in [
            ("size_then_records", &size, &owned),
            ("records_then_size", &owned, &size),
        ] {
            let base_bytes = serde_json::to_vec(&base)?;
            let initial = first.project(&raw, &base_bytes)?;
            let mut observation =
                json!({"activity":activity,"order":order,"first_report":initial.report});
            let candidate = if let Some(intermediate) = initial.candidate.as_deref() {
                let final_result = second.project(&raw, intermediate.as_bytes())?;
                observation["second_report"] = serde_json::to_value(&final_result.report)?;
                final_result.candidate.clone()
            } else {
                None
            };
            if let Some(candidate) = candidate {
                assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
                // Applying either operation again must retain all composed facts.
                for plan in [&size, &owned] {
                    let replay = plan.project(&raw, candidate.as_bytes())?;
                    assert_eq!(replay.candidate.as_deref(), Some(candidate.as_str()));
                }
                observation["candidate"] = serde_json::from_str(&candidate)?;
            } else {
                failures.push(format!("{activity}:{order}"));
            }
            observations.push(observation);
        }
        // The protocol guard must still reject independently supplied non-DNS context.
        let mut wrong = base.clone();
        wrong["network"]["protocol"] = json!("http");
        let bytes = serde_json::to_vec(&wrong)?;
        for plan in [&size, &owned] {
            assert!(plan.project(&raw, &bytes)?.candidate.is_none());
        }
    }
    if let Some(path) = env::var_os("ECSPECT_DNS_COMPOSITION_OUTPUT") {
        fs::write(path, serde_json::to_vec_pretty(&observations)?)?;
    }
    assert!(
        failures.is_empty(),
        "DNS_COMPOSITION_ROUTE_CONFLICT: {failures:?}"
    );
    Ok(())
}

#[test]
fn published_dns_classification_composes_with_native_size_conversion() -> Result<(), Error> {
    let root = env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let catalogue = Catalogue::load(&root)?;
    let table = evaluate(&root.join("correspondences/classes.ncl"), None)?;
    let rows = table
        .as_array()
        .ok_or_else(|| Error::Invalid("class table".into()))?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.dns_activity.original_size")?;
    let mut observations = Vec::new();
    let mut failures = Vec::new();
    for (activity, caption, action) in [
        (1, "Query", "query"),
        (2, "Response", "response"),
        (6, "Traffic", "traffic"),
    ] {
        let source_label = format!("{activity}: {caption}");
        let matches: Vec<_> = rows
            .iter()
            .filter(|r| {
                r["ocsf_classe"] == "dns_activity"
                    && r["ocsf_activites"]
                        .as_str()
                        .is_some_and(|s| s.split(" | ").any(|v| v == source_label))
            })
            .collect();
        assert_eq!(
            matches.len(),
            1,
            "one public classification per known DNS activity"
        );
        let row = matches[0];
        let sources: Vec<_> = row["ocsf_activites"]
            .as_str()
            .ok_or_else(|| Error::Invalid("source activities".into()))?
            .split(" | ")
            .collect();
        let targets: Vec<_> = row["ecspect_activites"]
            .as_str()
            .ok_or_else(|| Error::Invalid("target activities".into()))?
            .split(" | ")
            .collect();
        assert_eq!(sources.len(), targets.len());
        let index = sources
            .iter()
            .position(|s| *s == source_label)
            .ok_or_else(|| Error::Invalid("activity pair".into()))?;
        assert_eq!(targets[index], action);
        let context = json!({
            "@timestamp":"2026-11-20T12:00:00Z",
            "ecspect":{"class":row["ecspect_cible"],"activity":targets[index]},
            "event":{"kind":"event","category":["network"],"dataset":"qualification.dns.classification"},
            "network":{"protocol":"dns"},"source":{"ip":"192.0.2.20"}
        });
        let raw = serde_json::to_vec(
            &json!({"class_uid":4003,"activity_id":activity,"raw_data_size":42}),
        )?;
        let base = serde_json::to_vec(&context)?;
        let result = plan.project(&raw, &base)?;
        let mut observation =
            json!({"activity":activity,"classified_context":context,"report":result.report});
        if let Some(candidate) = result.candidate.as_deref() {
            let actual: Value = serde_json::from_str(candidate)?;
            assert_eq!(actual["ecspect"]["class"], "dns");
            assert_eq!(actual["ecspect"]["activity"], action);
            assert_eq!(actual["event"]["ecspect"]["original"]["size"], 42);
            assert_eq!(
                plan.project(&raw, candidate.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(candidate)
            );
            observation["candidate"] = actual;
        } else {
            failures.push(activity);
        }
        observations.push(observation);
    }
    if let Some(path) = env::var_os("ECSPECT_DNS_CLASSIFICATION_OUTPUT") {
        fs::write(path, serde_json::to_vec_pretty(&observations)?)?;
    }
    assert!(
        failures.is_empty(),
        "DNS_CLASSIFICATION_ROUTE_CONFLICT: {failures:?}"
    );
    Ok(())
}
