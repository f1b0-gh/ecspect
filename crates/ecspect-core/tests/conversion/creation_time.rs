//! Maintained finding creation pilot: source instants and expected edits are explicit.
//! Contexts come from the qualified unmapped input archive; generated outputs are not reused.
use ecspect_core::{
    Error, catalogue::Catalogue, conversion::ConversionPlan, raw_document::RawDocument,
};
use serde_json::{Value, json};
use std::{env, fs, io::Write, path::PathBuf};

fn refuse(plan: &ConversionPlan, source: &str, context: &[u8], reason: &str) -> Result<(), Error> {
    let result = plan.project(source.as_bytes(), context)?;
    assert!(result.candidate.is_none());
    assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
    assert_eq!(result.original, source.as_bytes());
    assert_eq!(result.context, context);
    assert!(!result.report.complete_source_conversion);
    Ok(())
}

#[test]
#[ignore = "maintained creation time family; independently qualified input contexts"]
fn maintained_creation_time_preserves_independent_contexts() -> Result<(), Error> {
    let root = PathBuf::from(
        env::var_os("ECSPECT_CREATION_ROOT")
            .ok_or_else(|| Error::Invalid("temporal root required".into()))?,
    )
    .canonicalize()?;
    let input = PathBuf::from(
        env::var_os("ECSPECT_CREATION_CONTEXTS")
            .ok_or_else(|| Error::Invalid("temporal contexts required".into()))?,
    );
    let fixtures: Value = serde_json::from_slice(&fs::read(input)?)?;
    assert_eq!(
        fixtures["archive_sha256"],
        "fac92002857852eea49b431d3d40e786d4b177ead60f22c88c8884859ad5ec3c"
    );
    assert_eq!(
        fixtures["review_sha256"],
        "492d591afbd175ca574c42f1bf169bf126902b09e4876df6ac008e5a7559b882"
    );
    assert_eq!(fixtures["fixture_timestamp"], "2026-11-20T12:00:00Z");
    assert_eq!(fixtures["fixture_epoch_millis"], 1795176000000_i64);
    let selected = env::var("ECSPECT_CREATION_BINDING")
        .map_err(|_| Error::Invalid("explicit temporal binding required".into()))?;
    let families = fixtures["families"]
        .as_array()
        .ok_or_else(|| Error::Invalid("context families required".into()))?;
    assert_eq!(families.len(), 7);
    let found: Vec<_> = families.iter().filter(|f| f["id"] == selected).collect();
    assert_eq!(found.len(), 1);
    let fixture = found[0];
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, &selected)?;
    assert_eq!(
        serde_json::to_value(&plan.identity().source)?,
        fixture["source"]
    );
    let uid = plan.identity().source.class_uid;
    let contexts = fixture["routes"]
        .as_array()
        .ok_or_else(|| Error::Invalid("context routes required".into()))?;
    let mut expected_activities = std::collections::BTreeSet::new();
    for row in contexts {
        assert!(
            expected_activities.insert(
                row["activity"]
                    .as_u64()
                    .ok_or_else(|| Error::Invalid("context activity required".into()))?
            )
        );
    }
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<std::collections::BTreeSet<_>>(),
        expected_activities
    );
    let mut routes = Vec::new();
    for row in contexts {
        let activity = row["activity"]
            .as_u64()
            .ok_or_else(|| Error::Invalid("context activity required".into()))?;
        let mut base = row["context"].clone();
        assert_eq!(base["@timestamp"], "2026-11-20T12:00:00Z");
        assert!(base["event"].get("sequence").is_none());
        base["event"]["sequence"] = json!(9007199254740993_u64);
        assert!(base["event"].get("created").is_none());
        assert!(base["event"].get("ingested").is_none());
        base["event"]["created"] = json!("2026-11-20T12:00:01Z");
        base["event"]["ingested"] = json!("2026-11-20T12:00:02Z");
        assert!(base.pointer("/ecspect/target/finding/created_at").is_none());
        let bytes = serde_json::to_vec(&base)?;
        let mut witnesses = Vec::new();
        for (label, fields, existing, generated) in [
            (
                "insert_epoch",
                r#""time":1735689600000"#,
                None,
                Some("2025-01-01T00:00:00.000Z"),
            ),
            (
                "insert_exact_exponent",
                r#""time":1735689600000e0"#,
                None,
                Some("2025-01-01T00:00:00.000Z"),
            ),
            (
                "insert_pair_utc",
                r#""time":1735689600000,"time_dt":"2025-01-01T00:00:00Z""#,
                None,
                Some("2025-01-01T00:00:00.000Z"),
            ),
            (
                "insert_pair_offset",
                r#""time":1735689600000,"time_dt":"2025-01-01T01:00:00+01:00""#,
                None,
                Some("2025-01-01T00:00:00.000Z"),
            ),
            (
                "insert_pair_zero_precision",
                r#""time":1735689600000,"time_dt":"2025-01-01T00:00:00.000000000000Z""#,
                None,
                Some("2025-01-01T00:00:00.000Z"),
            ),
            (
                "existing_text",
                r#""time":1735689600000"#,
                Some(json!("2025-01-01T00:00:00Z")),
                None,
            ),
            (
                "existing_numeric",
                r#""time":1735689600000"#,
                Some(json!(1735689600000_i64)),
                None,
            ),
            (
                "existing_offset",
                r#""time":1735689600000"#,
                Some(json!("2025-01-01T01:00:00+01:00")),
                None,
            ),
            (
                "insert_epoch_zero",
                r#""time":0"#,
                None,
                Some("1970-01-01T00:00:00.000Z"),
            ),
            (
                "insert_before_epoch",
                r#""time":-1"#,
                None,
                Some("1969-12-31T23:59:59.999Z"),
            ),
            (
                "independent_numeric_timestamp",
                r#""time":1735689600000"#,
                None,
                Some("2025-01-01T00:00:00.000Z"),
            ),
            (
                "independent_collection_pairs",
                r#""time":1735689600000"#,
                None,
                Some("2025-01-01T00:00:00.000Z"),
            ),
        ] {
            let mut ctx = base.clone();
            if label == "independent_numeric_timestamp" {
                ctx["@timestamp"] = json!(1795176000000_i64);
            }
            if label == "independent_collection_pairs" {
                ctx["event"]["created"] = json!([1795176001000_i64, "2026-11-20T12:00:01Z"]);
                ctx["event"]["ingested"] = json!([1795176002000_i64, "2026-11-20T12:00:02Z"]);
            }
            if let Some(existing) = existing {
                ctx["ecspect"]["target"]["finding"]["created_at"] = existing;
            }
            let mut expected = ctx.clone();
            if let Some(generated) = generated {
                expected["ecspect"]["target"]["finding"]["created_at"] = json!(generated);
            }
            let source = format!(
                r#"{{"class_uid":{uid},"activity_id":{activity},{fields},"message":"not normalized","provider_extra":true}}"#
            );
            let ctx_bytes = serde_json::to_vec(&ctx)?;
            let result = plan.project(source.as_bytes(), &ctx_bytes)?;
            let output = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{label}: {:?}", result.report)))?;
            assert_eq!(serde_json::from_str::<Value>(output)?, expected);
            assert_eq!(result.original, source.as_bytes());
            assert_eq!(result.context, ctx_bytes);
            assert!(!result.report.complete_source_conversion);
            assert!(result.report.refusal.is_none());
            assert_eq!(result.report.unconverted_source_attributes, ["message"]);
            assert_eq!(result.report.unrecognized_source_key_count, 1);
            let document = RawDocument::parse(output.as_bytes())?;
            assert_eq!(
                document
                    .root()
                    .get("event")
                    .and_then(|v| v.get("sequence"))
                    .and_then(|v| v.number_token()),
                Some("9007199254740993")
            );
            assert_eq!(
                plan.project(source.as_bytes(), output.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(output)
            );
            witnesses.push(
                json!({"case":label,"source_json":source,"context":ctx,"expected":expected,
                "candidate":output,"candidate_sha256":result.report.candidate_sha256}),
            );
        }
        let invalid = [
            ("absent", "", "source_value"),
            (
                "alias_only",
                r#", "time_dt":"2025-01-01T00:00:00Z""#,
                "source_value",
            ),
            ("null", r#", "time":null"#, "source_value"),
            ("boolean", r#", "time":true"#, "source_value"),
            ("string", r#", "time":"1735689600000""#, "source_value"),
            (
                "fraction",
                r#", "time":1735689600000.000000000001"#,
                "source_value",
            ),
            (
                "range",
                r#", "time":9223372036854775807"#,
                "source_time_range",
            ),
            (
                "offset_missing",
                r#", "time":1735689600000,"time_dt":"2025-01-01T00:00:00""#,
                "source_time_offset",
            ),
            (
                "offset_unknown",
                r#", "time":1735689600000,"time_dt":"2025-01-01T00:00:00-00:00""#,
                "source_time_offset",
            ),
            (
                "pair_conflict",
                r#", "time":1735689600000,"time_dt":"2025-01-01T00:00:01Z""#,
                "source_time_conflict",
            ),
            (
                "precision",
                r#", "time":1735689600000,"time_dt":"2025-01-01T00:00:00.0001Z""#,
                "source_time_precision",
            ),
            (
                "leap_second",
                r#", "time":1735689600000,"time_dt":"2016-12-31T23:59:60Z""#,
                "source_time_leap_second",
            ),
            (
                "null_alias",
                r#", "time":1735689600000,"time_dt":null"#,
                "source_value",
            ),
            (
                "numeric_alias",
                r#", "time":1735689600000,"time_dt":1735689600000"#,
                "source_value",
            ),
            ("array", r#", "time":[1735689600000]"#, "source_value"),
        ];
        let mut refusals = Vec::new();
        for (label, fields, reason) in invalid {
            let source = format!(r#"{{"class_uid":{uid},"activity_id":{activity}{fields}}}"#);
            refuse(&plan, &source, &bytes, reason)?;
            refusals
                .push(json!({"case":label,"source_json":source,"context":base,"reason":reason}));
        }
        let source =
            format!(r#"{{"class_uid":{uid},"activity_id":{activity},"time":1735689600000}}"#);
        for (label, value) in [
            ("creation_conflict", json!("2025-01-01T00:00:01Z")),
            ("creation_null", Value::Null),
            (
                "creation_array",
                json!([1735689600000_i64, "2025-01-01T00:00:00Z"]),
            ),
            ("creation_boolean", json!(true)),
        ] {
            let mut conflicting = base.clone();
            conflicting["ecspect"]["target"]["finding"]["created_at"] = value;
            refuse(
                &plan,
                &source,
                &serde_json::to_vec(&conflicting)?,
                "target_conflict",
            )?;
            refusals.push(json!({"case":label,"source_json":source,"context":conflicting,"reason":"target_conflict"}));
        }
        let mut blocked = base.clone();
        blocked["ecspect"]["target"]["finding"] = json!("blocked");
        refuse(
            &plan,
            &source,
            &serde_json::to_vec(&blocked)?,
            "representation",
        )?;
        refusals.push(json!({"case":"scalar_parent","source_json":source,"context":blocked,"reason":"representation"}));
        let mut invalid_context = base.clone();
        invalid_context["event"]["category"] = json!(["__invalid_category"]);
        refuse(
            &plan,
            &source,
            &serde_json::to_vec(&invalid_context)?,
            "target_invalid",
        )?;
        refusals.push(json!({"case":"context_invalid","source_json":source,"context":invalid_context,"reason":"target_invalid"}));
        assert_eq!(witnesses.len(), 12);
        assert_eq!(refusals.len(), 21);
        routes.push(json!({"activity":activity,"accepted":12,"refused":21,"witnesses":witnesses,"refusals":refusals}));
    }
    let output = PathBuf::from(
        env::var_os("ECSPECT_CREATION_REPORT")
            .ok_or_else(|| Error::Invalid("fresh temporal report required".into()))?,
    );
    let report = json!({"catalogue_root":root,"identity":plan.identity(),"routes":routes,
        "accepted":contexts.len()*12,"refused":contexts.len()*21,"complete_source_conversion":false,"creation_family_complete":false});
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    file.write_all(&serde_json::to_vec_pretty(&report)?)?;
    file.flush()?;
    Ok(())
}
