//! WHOIS member preservation under an independently associated OSINT owner.
//! Text alias admission is not complete lexical OCSF validation.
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
#[test]
fn supplied_whois_members_keep_their_names_values_and_source_occurrence() -> Result<(), Error> {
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
        "../../../fixtures/conversion/whois/members-declaration.json"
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
    let source = |whois: Value| {
        serde_json::to_vec(&json!({"class_uid":5021,"osint":[{"uid":"A","whois":whois}]}))
    };
    let whois = json!({"domain":"example.test","isp":"ISP","isp_org":"Parent ISP","name_servers":["ns.example.test","ns.example.test"],"subdomains":["a.example.test","a.example.test"],"email_addr":"abuse@example.test","phone_number":"+33 1 00 00 00 00","registrar":"Registrar","status":"clientTransferProhibited","subnet":"192.0.2.0/24","dnssec_status_id":1,"dnssec_status":"Signed","created_time":0,"created_time_dt":"1970-01-01T01:00:00+01:00","last_seen_time":1,"last_seen_time_dt":"1970-01-01T00:00:00.001Z","domain_contacts":[{"type_id":5,"email_addr":"contact@example.test","phone_number":"+33 2 00 00 00 00","name":"Abuse","uid":"contact-A"}]});
    let raw = source(whois.clone())?;
    let out = plan
        .project(&raw, &context, &proof(&raw, &context))
        .map_err(|e| Error::Invalid(format!("WHOIS members {e:?}")))?;
    let value: Value = serde_json::from_str(&out.candidate)?;
    assert_eq!(value["entity"]["target"][0]["name"], "example.test");
    let fields = value["entity"]["target"][0]["ecspect"]["whois"]
        .as_object()
        .ok_or_else(|| Error::Invalid("missing WHOIS metadata".into()))?;
    for (src, dst) in [
        ("isp", "isp"),
        ("isp_org", "isp_org"),
        ("name_servers", "name_servers"),
        ("subdomains", "subdomains"),
        ("email_addr", "abuse_email"),
        ("phone_number", "abuse_phone"),
        ("registrar", "registrar"),
        ("status", "status"),
        ("subnet", "subnet"),
        ("created_time", "created_at"),
        ("created_time_dt", "created_at_datetime"),
        ("last_seen_time", "last_updated_or_seen_at"),
        ("last_seen_time_dt", "last_updated_or_seen_at_datetime"),
        ("dnssec_status", "dnssec_status_label"),
    ] {
        assert_eq!(fields.get(dst), Some(&whois[src]), "{src}");
        assert!(
            out.fields
                .iter()
                .any(|p| p.source == format!("/osint/0/whois/{src}")
                    && p.target == format!("/entity/target/0/ecspect/whois/{dst}")),
            "missing provenance {src}"
        );
    }
    assert_eq!(fields.get("dnssec_status"), Some(&json!("signed")));
    assert_eq!(fields.get("contacts_reported"), Some(&json!(true)));
    assert_eq!(
        value["entity"]["target"][1]["ecspect"]["domain_contact"]["email"],
        "contact@example.test"
    );
    assert!(
        !out.unconverted_source_paths
            .iter()
            .any(|p| p.contains("/whois/")),
        "{:?}",
        out.unconverted_source_paths
    );
    let empty = source(json!({"name_servers":[],"subdomains":[]}))?;
    let out = plan
        .project(&empty, &context, &proof(&empty, &context))
        .map_err(|e| Error::Invalid(format!("empty collections {e:?}")))?;
    let value: Value = serde_json::from_str(&out.candidate)?;
    assert_eq!(
        value["entity"]["target"][0]["ecspect"]["whois"],
        json!({"name_servers":[],"subdomains":[]})
    );
    for (field, bad) in [
        ("subdomains", json!("a.example.test")),
        ("subdomains", json!(["a.example.test", null])),
        ("subnet", json!(42)),
        ("registrar", Value::Null),
        ("email_addr", json!(["abuse@example.test"])),
    ] {
        let mut bad_whois = whois.clone();
        bad_whois[field] = bad;
        let raw = source(bad_whois)?;
        assert!(
            plan.project(&raw, &context, &proof(&raw, &context))
                .is_err(),
            "accepted malformed {field}"
        );
    }
    Ok(())
}
