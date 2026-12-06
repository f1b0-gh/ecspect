//! Preserve independently supplied WHOIS temporal facts; never infer collection times.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociatedLinkedRecordPlan, AssociationDeclaration, OccurrencePair},
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
fn proof(source: &[u8], context: &[u8]) -> AssociationDeclaration {
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    AssociationDeclaration {
        source_sha256: hash(source),
        context_sha256: hash(context),
        pairs: vec![OccurrencePair {
            source: "/osint/0".into(),
            target: "/threat/indicator/0".into(),
        }],
    }
}
fn source(whois: &str) -> Vec<u8> {
    format!(r#"{{"class_uid":5021,"osint":[{{"uid":"A","whois":{whois}}}]}}"#).into_bytes()
}
#[test]
fn linked_whois_times_preserve_supplied_forms_and_refuse_disagreement() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/osint_inventory".into(),
        },
    )?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/contacts-reference.json"
    ))?;
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/timestamps-declaration.json"
    ))?;
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    )?;
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-26T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois"},"threat":{"indicator":[{"id":["A"],"name":"example.test","type":"domain-name"}]}}),
    )?;
    for (raw, want) in [
        ("{}", json!({})),
        (r#"{"created_time":-1}"#, json!({"created_at":-1})),
        (
            r#"{"created_time_dt":"1970-01-01T01:00:01.001+01:00"}"#,
            json!({"created_at_datetime":"1970-01-01T01:00:01.001+01:00"}),
        ),
        (
            r#"{"created_time":1.001e3,"created_time_dt":"1970-01-01T00:00:01.001000Z"}"#,
            json!({"created_at":1001,"created_at_datetime":"1970-01-01T00:00:01.001000Z"}),
        ),
        (
            r#"{"created_time":-62135596800000,"last_seen_time":253402300799999}"#,
            json!({"created_at":-62135596800000i64,"last_updated_or_seen_at":253402300799999i64}),
        ),
        (
            r#"{"created_time":0,"last_seen_time":1,"last_seen_time_dt":"1970-01-01T01:00:00.001+01:00"}"#,
            json!({"created_at":0,"last_updated_or_seen_at":1,"last_updated_or_seen_at_datetime":"1970-01-01T01:00:00.001+01:00"}),
        ),
        (
            r#"{"created_time":0,"domain_contacts":[{"type_id":4}]}"#,
            json!({"created_at":0,"contacts_reported":true}),
        ),
    ] {
        let source = source(raw);
        let output = plan
            .project(&source, &context, &proof(&source, &context))
            .map_err(|e| Error::Invalid(format!("WHOIS time {raw}: {e:?}")))?;
        let actual: Value = serde_json::from_str(&output.candidate)?;
        assert_eq!(
            actual["entity"]["target"][0]["ecspect"]
                .get("whois")
                .cloned()
                .unwrap_or(json!({})),
            want
        );
        assert!(
            !output
                .unconverted_source_paths
                .iter()
                .any(|p| p.contains("created_time") || p.contains("last_seen_time"))
        );
        if !raw.contains("domain_contacts") {
            let replay = plan
                .project(
                    &source,
                    output.candidate.as_bytes(),
                    &proof(&source, output.candidate.as_bytes()),
                )
                .map_err(|e| Error::Invalid(format!("time replay {e:?}")))?;
            assert_eq!(replay.candidate, output.candidate);
            if raw.contains("created_time") {
                let absent = source_bytes_without_times();
                assert!(
                    plan.project(
                        &absent,
                        output.candidate.as_bytes(),
                        &proof(&absent, output.candidate.as_bytes())
                    )
                    .is_err()
                );
            }
        } else {
            assert_eq!(actual["entity"]["target"][1]["sub_type"], "billing");
        }
    }
    for raw in [
        r#"{"created_time":null}"#,
        r#"{"created_time":"1"}"#,
        r#"{"created_time":true}"#,
        r#"{"created_time":1.1}"#,
        r#"{"created_time":253402300800000}"#,
        r#"{"created_time":-62135596800001}"#,
        r#"{"created_time":9223372036854775808}"#,
        r#"{"created_time_dt":null}"#,
        r#"{"created_time_dt":"2026-02-30T00:00:00Z"}"#,
        r#"{"created_time_dt":"1970-01-01T00:00:00.0001Z"}"#,
        r#"{"created_time_dt":"1970-01-01T00:00:00-00:00"}"#,
        r#"{"created_time_dt":"1970-01-01T00:00:60Z"}"#,
        r#"{"created_time_dt":"1970-01-01T00:00:00"}"#,
        r#"{"created_time":0,"created_time_dt":"1970-01-01T00:00:00.001Z"}"#,
        r#"{"created_time":0,"last_seen_time":1,"last_seen_time_dt":"1970-01-01T00:00:00Z"}"#,
    ] {
        let source = source(raw);
        assert!(
            plan.project(&source, &context, &proof(&source, &context))
                .is_err(),
            "{raw}"
        );
    }
    for (field, value) in [
        ("source_field", json!("domain")),
        ("source_datetime_field", json!("last_seen_time_dt")),
        ("target_millis", json!("ecspect.whois.status")),
        ("target_datetime", json!("id")),
        ("target_datetime", json!("ecspect.whois.created_at")),
    ] {
        let mut bad = declaration.clone();
        bad["linked_records"][0]["timestamps"][0][field] = value;
        assert!(
            AssociatedLinkedRecordPlan::compile(&bad, &reference, "osint_inventory_info", &native)
                .is_err(),
            "{field}"
        );
    }
    for (field, key, value) in [
        ("created_time", "is_array", json!(true)),
        ("created_time", "is_array", json!("false")),
        ("created_time", "requirement", json!(null)),
        ("created_time_dt", "profiles", json!([])),
        ("created_time_dt", "description", json!("Another instant")),
    ] {
        let mut bad = reference.clone();
        bad["objects"]["whois"]["attributes"][field][key] = value;
        assert!(
            AssociatedLinkedRecordPlan::compile(
                &declaration,
                &bad,
                "osint_inventory_info",
                &native
            )
            .is_err(),
            "{field}.{key}"
        );
    }
    for field in ["created_time", "created_time_dt"] {
        let mut required = reference.clone();
        required["objects"]["whois"]["attributes"][field]["requirement"] = json!("required");
        let required = AssociatedLinkedRecordPlan::compile(
            &declaration,
            &required,
            "osint_inventory_info",
            &native,
        )?;
        let raw = source("{}");
        assert!(
            required
                .project(&raw, &context, &proof(&raw, &context))
                .is_err()
        );
    }
    Ok(())
}
fn source_bytes_without_times() -> Vec<u8> {
    source("{}")
}
