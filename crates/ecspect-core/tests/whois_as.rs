//! Nested AS ownership and exact signed-long projection; not ASN allocation validation.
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
        pairs: vec![
            OccurrencePair {
                source: "/osint/0".into(),
                target: "/threat/indicator/0".into(),
            },
            OccurrencePair {
                source: "/osint/1".into(),
                target: "/threat/indicator/1".into(),
            },
        ],
    }
}
#[test]
fn nested_whois_as_preserves_owner_exact_values_presence_and_replay() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/osint_inventory".into(),
        },
    )?;
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/as-reference.json"
    ))?;
    let declaration: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/as-declaration.json"
    ))?;
    let plan = AssociatedLinkedRecordPlan::compile(
        &declaration,
        &reference,
        "osint_inventory_info",
        &native,
    )?;
    let context = serde_json::to_vec(
        &json!({"@timestamp":"2026-11-27T12:00:00Z","event":{"kind":"enrichment","action":"log","dataset":"qualification.whois_as"},"threat":{"indicator":[{"id":["A"],"name":"a.test","type":"domain-name"},{"id":["B"],"name":"b.test","type":"domain-name"}]}}),
    )?;
    let source = |value: &str| {
        r#"{"class_uid":5021,"osint":[{"uid":"A","whois":{"domain":"a.test","autonomous_system":VALUE}},{"uid":"B","whois":{"domain":"b.test","autonomous_system":{"number":64513,"name":"Second AS"}}}]}"#.replace("VALUE",value).into_bytes()
    };
    for (token, expected) in [
        ("64512", 64512_i64),
        ("4294967295", 4294967295),
        ("9007199254740993", 9007199254740993),
        ("9.007199254740993e15", 9007199254740993),
        ("9223372036854775807", i64::MAX),
        ("-9223372036854775808", i64::MIN),
        ("-0.0", 0),
    ] {
        let raw = source(&format!(r#"{{"number":{token},"name":"First AS"}}"#));
        let out = plan
            .project(&raw, &context, &proof(&raw, &context))
            .map_err(|e| Error::Invalid(format!("WHOIS AS {e:?}")))?;
        let value: Value = serde_json::from_str(&out.candidate)?;
        assert_eq!(
            value["entity"]["target"][0]["ecspect"]["whois"]["as"]["number"].as_i64(),
            Some(expected)
        );
        assert_eq!(
            value["entity"]["target"][0]["ecspect"]["whois"]["as"]["organization"]["name"],
            "First AS"
        );
        assert_eq!(
            value["entity"]["target"][1]["ecspect"]["whois"]["as"],
            json!({"number":64513,"organization":{"name":"Second AS"}})
        );
        assert!(value["threat"]["indicator"][0].get("as").is_none());
        assert!(out.fields.iter().any(|pair| pair.source
            == "/osint/0/whois/autonomous_system/number"
            && pair.target == "/entity/target/0/ecspect/whois/as/number"));
        assert!(
            !out.unconverted_source_paths
                .iter()
                .any(|p| p.contains("autonomous_system"))
        );
        let replay = plan
            .project(
                &raw,
                out.candidate.as_bytes(),
                &proof(&raw, out.candidate.as_bytes()),
            )
            .map_err(|e| Error::Invalid(format!("AS replay {e:?}")))?;
        assert_eq!(replay.candidate, out.candidate);
        let mut conflict = value;
        conflict["entity"]["target"][0]["ecspect"]["whois"]["as"]["number"] = json!(42);
        let conflict = serde_json::to_vec(&conflict)?;
        assert!(
            plan.project(&raw, &conflict, &proof(&raw, &conflict))
                .is_err()
        );
    }
    for good in [r#"{"number":64512}"#, r#"{"name":"Only name"}"#] {
        let raw = source(good);
        assert!(plan.project(&raw, &context, &proof(&raw, &context)).is_ok());
    }
    let raw = source(r#"{"number":64512,"unmapped_member":"retained in source"}"#);
    let out = plan
        .project(&raw, &context, &proof(&raw, &context))
        .map_err(|e| Error::Invalid(format!("AS extra member {e:?}")))?;
    assert!(
        out.unconverted_source_paths
            .iter()
            .any(|p| p == "/osint/0/whois/autonomous_system/unmapped_member")
    );
    let mut absent: Value = serde_json::from_slice(&raw)?;
    absent["osint"][0]["whois"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("missing test WHOIS object".into()))?
        .remove("autonomous_system");
    let absent = serde_json::to_vec(&absent)?;
    let absent_out = plan
        .project(&absent, &context, &proof(&absent, &context))
        .map_err(|e| Error::Invalid(format!("AS absent {e:?}")))?;
    let absent_value: Value = serde_json::from_str(&absent_out.candidate)?;
    assert!(
        absent_value["entity"]["target"][0]["ecspect"]["whois"]
            .get("as")
            .is_none()
    );
    assert!(
        plan.project(
            &absent,
            out.candidate.as_bytes(),
            &proof(&absent, out.candidate.as_bytes())
        )
        .is_err()
    );
    let mut later_invalid: Value = serde_json::from_slice(&raw)?;
    later_invalid["osint"][1]["whois"]["autonomous_system"]["number"] = json!("not an integer");
    let later_invalid = serde_json::to_vec(&later_invalid)?;
    assert!(
        plan.project(&later_invalid, &context, &proof(&later_invalid, &context))
            .is_err()
    );
    for bad in [
        "null",
        "[]",
        "{}",
        r#"{"number":null}"#,
        r#"{"number":"64512"}"#,
        r#"{"number":1.5}"#,
        r#"{"number":9223372036854775808}"#,
        r#"{"number":-9223372036854775809}"#,
        r#"{"number":64512,"name":null}"#,
    ] {
        let raw = source(bad);
        assert!(
            plan.project(&raw, &context, &proof(&raw, &context))
                .is_err(),
            "accepted {bad}"
        );
    }
    let mut missing = declaration.clone();
    missing["linked_records"][0]["integers"] = json!([]);
    assert!(
        AssociatedLinkedRecordPlan::compile(&missing, &reference, "osint_inventory_info", &native)
            .is_err()
    );
    for bad in [
        json!({"type":"string_t","requirement":"recommended"}),
        json!({"type":"integer_t","is_array":true,"requirement":"recommended"}),
        json!({"type":"integer_t","enum":{"1":{"caption":"one"}},"requirement":"recommended"}),
    ] {
        let mut r = reference.clone();
        r["objects"]["autonomous_system"]["attributes"]["number"] = bad;
        assert!(
            AssociatedLinkedRecordPlan::compile(&declaration, &r, "osint_inventory_info", &native)
                .is_err()
        );
    }
    Ok(())
}
