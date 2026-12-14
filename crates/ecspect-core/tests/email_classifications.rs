//! Singleton and list classifications retain explicit occurrence provenance.
#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};
fn activity(v: &mut Value, id: u64) {
    if (1..=5).contains(&id) {
        v["ecspect"]["activity"] = json!(match id {
            1 => "send",
            2 => "receive",
            3 => "scan",
            4 => "trace",
            _ => "relay",
        });
    } else {
        if let Some(m) = v["ecspect"].as_object_mut() {
            m.remove("class");
            m.remove("activity");
        }
        v["ecspect"]["normalization"] = json!({"unmapped":[{"source_field":"activity_id","reason":"unknown_value","source_value":id.to_string()}]});
    }
}
fn run(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
) -> Result<(Option<Value>, Value), Error> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let out = plan.project(&source, &context)?;
    assert_eq!(out.original, source);
    assert_eq!(out.context, context);
    assert!(!out.report.complete_source_conversion);
    if out.candidate.is_some() {
        assert!(out.report.refusal.is_none());
        assert!(
            out.report
                .target_validation
                .as_ref()
                .is_some_and(|v| v.structure_valid())
        );
    } else {
        assert!(out.report.refusal.is_some());
    }
    Ok((
        out.candidate
            .as_deref()
            .map(serde_json::from_str)
            .transpose()?,
        serde_json::to_value(out.report)?,
    ))
}
#[test]
fn classification_origins_enums_and_identity_survive_all_email_routes() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut declaration: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    declaration["anchored_record_groups"][0]["children"] = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/children.json"
    ))?;
    declaration["anchored_record_groups"][0]["urls"] = json!([{
        "source":"src_url", "reference":"job_url_ref", "binding":"embedded_email_classification_job_url"
    }]);
    let linked: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/linked-declarations.json"
    ))?;
    declaration["anchored_record_groups"][0]["linked_records"] = json!([linked["policy"]]);
    declaration["anchored_record_groups"][0]["children"][0]["linked_records"] =
        json!([linked["rule"]]);
    declaration["anchored_record_groups"][0]["meaning"] = json!(
        "Declared classification facts, exact integers, typed discoveries and occurrences, literal job URL references and linked policy, group and rule records. Preserves each owner and both singleton/list origins, and reports unconverted members."
    );
    let begin = Instant::now();
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.email_activity.classifications",
    )?;
    let groups: Vec<ecspect_core::conversion::AnchoredRecordGroup> =
        serde_json::from_value(declaration["anchored_record_groups"].clone())?;
    assert_eq!(
        serde_json::to_value(plan.anchored_record_groups())?,
        serde_json::to_value(groups)?
    );
    assert_eq!(plan.identity().id, "ocsf.email_activity.classifications");
    println!("preparation_seconds={:.6}", begin.elapsed().as_secs_f64());
    let begin = Instant::now();
    let source: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/source.json"
    ))?;
    let context: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/context.json"
    ))?;
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/expected.json"
    ))?;
    for id in [1, 2, 3, 4, 5, 0, 99] {
        let mut src = source.clone();
        src["activity_id"] = json!(id);
        let mut ctx = context.clone();
        activity(&mut ctx, id);
        let mut want = expected.clone();
        activity(&mut want, id);
        let (got, report) = run(&plan, &src, &ctx)?;
        assert_eq!(got, Some(want.clone()), "{report}");
        assert_eq!(
            report["anchored_record_groups"][0]["records"][0]["source"],
            "/email/data_classification"
        );
        assert_eq!(
            report["anchored_record_groups"][0]["records"][1]["source"],
            "/email/data_classifications/0"
        );
        assert_eq!(run(&plan, &src, &want)?.0, Some(want.clone()));
        let mut only_list = src.clone();
        if let Some(m) = only_list["email"].as_object_mut() {
            m.remove("data_classification");
        }
        let (got, report) = run(&plan, &only_list, &ctx)?;
        let got = got.ok_or_else(|| Error::Invalid(format!("list refused: {report}")))?;
        assert_eq!(
            got["email"]["ecspect"]["classification_sources"],
            json!({"list_refs":["/email/ecspect/classification/0","/email/ecspect/classification/1"]})
        );
        assert_eq!(
            got["email"]["ecspect"]["classification"]
                .as_array()
                .map(Vec::len),
            Some(2)
        );
        let mut only_single = src.clone();
        if let Some(m) = only_single["email"].as_object_mut() {
            m.remove("data_classifications");
        }
        let (got, report) = run(&plan, &only_single, &ctx)?;
        let got = got.ok_or_else(|| Error::Invalid(format!("singleton refused: {report}")))?;
        assert_eq!(
            got["email"]["ecspect"]["classification_sources"],
            json!({"single_ref":"/email/ecspect/classification/0"})
        );
        let mut empty = only_list.clone();
        empty["email"]["data_classifications"] = json!([]);
        let (got, report) = run(&plan, &empty, &ctx)?;
        let got = got.ok_or_else(|| Error::Invalid(format!("empty refused: {report}")))?;
        assert_eq!(got["email"]["ecspect"]["classification"], json!([]));
        assert_eq!(
            got["email"]["ecspect"]["classification_sources"],
            json!({"list_refs":[]})
        );
        let mut absent = only_single.clone();
        if let Some(m) = absent["email"].as_object_mut() {
            m.remove("data_classification");
            m.remove("message_uid");
        }
        assert_eq!(run(&plan, &absent, &ctx)?.0, Some(ctx.clone()));
        assert!(run(&plan, &absent, &want)?.0.is_none());
        // A reference for an absent source form must not be silently retained.
        assert!(run(&plan, &only_single, &want)?.0.is_none());
        assert!(run(&plan, &only_list, &want)?.0.is_none());
        for (pointer, value) in [
            ("/email/data_classification", Value::Null),
            ("/email/data_classification", json!([])),
            ("/email/data_classification", json!({})),
            ("/email/data_classifications", json!({})),
            ("/email/data_classifications", json!([null])),
            ("/email/data_classification/category_id", json!(7)),
            ("/email/data_classification/category_id", json!("1")),
            ("/email/data_classification/category", json!("Financial")),
            ("/email/data_classification/confidentiality_id", Value::Null),
            ("/email/data_classifications/0/category", json!("")),
        ] {
            let mut bad = src.clone();
            *bad.pointer_mut(pointer)
                .ok_or_else(|| Error::Invalid("fixture pointer".into()))? = value;
            assert!(run(&plan, &bad, &ctx)?.0.is_none(), "{pointer}");
        }
        let mut wrong = ctx.clone();
        wrong["email"]["message_id"] = json!("other");
        assert!(run(&plan, &src, &wrong)?.0.is_none());
        let mut conflict = want.clone();
        conflict["email"]["ecspect"]["classification_sources"]["single_ref"] =
            json!("/email/ecspect/classification/2");
        assert!(run(&plan, &src, &conflict)?.0.is_none());
    }
    // Managed values and their origins are relative to the independently resolved email owner.
    let mut array = context.clone();
    array["email"] = json!([context["email"].clone()]);
    array["ecspect"]["target"]["email_source"]["message_uid_ref"] = json!("/email/0/message_id");
    array["ecspect"]["target"]["email_source"]["from_ref"] = json!("/email/0/from/address/0");
    let (got, report) = run(&plan, &source, &array)?;
    let got = got.ok_or_else(|| Error::Invalid(format!("array owner refused: {report}")))?;
    assert_eq!(
        got["email"][0]["ecspect"]["classification_sources"]["single_ref"],
        "/email/0/ecspect/classification/0"
    );
    let mut unknown = source.clone();
    unknown["email"]["data_classification"]["future/key"] = json!({"kept":"raw"});
    let (got, report) = run(&plan, &unknown, &context)?;
    assert_eq!(got, Some(expected));
    assert_eq!(
        report["anchored_record_groups"][0]["unconverted_source_paths"],
        json!(["/email/data_classification/future~1key"])
    );
    let mut label_only = source.clone();
    if let Some(m) = label_only["email"]["data_classification"].as_object_mut() {
        m.remove("category_id");
    }
    let (got, report) = run(&plan, &label_only, &context)?;
    let got = got.ok_or_else(|| Error::Invalid(format!("label-only refused: {report}")))?;
    assert!(
        got["email"]["ecspect"]["classification"][0]
            .get("data_category")
            .is_none()
    );
    assert_eq!(
        got["email"]["ecspect"]["classification"][0]["data_category_label"],
        "Personal"
    );
    let mut only_single = source.clone();
    if let Some(m) = only_single["email"].as_object_mut() {
        m.remove("data_classifications");
    }
    let (got, report) = run(&plan, &only_single, &context)?;
    let mut orphan = got.ok_or_else(|| Error::Invalid(format!("singleton refused: {report}")))?;
    orphan["email"]["ecspect"]["classification_sources"]["list_refs"] = json!([]);
    let (got, report) = run(&plan, &only_single, &orphan)?;
    assert!(got.is_none());
    assert_eq!(report["refusal"], "target_without_source");
    let mut too_many = source.clone();
    too_many["email"]["data_classifications"] = json!(vec![json!({"category_id":1}); 4096]);
    let (got, report) = run(&plan, &too_many, &context)?;
    assert!(got.is_none());
    assert_eq!(report["refusal"], "output_limit");
    let precise = serde_json::to_string(&source)?.replacen(
        "\"category_id\":1",
        "\"category_id\":1.00000000000000000000001",
        1,
    );
    assert!(
        plan.project(precise.as_bytes(), &serde_json::to_vec(&context)?)?
            .candidate
            .is_none()
    );
    let mut encoded = serde_json::to_string(&context)?;
    encoded.pop();
    encoded.push_str(r#", "opaque":{"wide":1e999,"negative_zero":-0.00}}"#);
    let encoded_source = serde_json::to_vec(&source)?;
    let out = plan.project(&encoded_source, encoded.as_bytes())?;
    let candidate = out
        .candidate
        .ok_or_else(|| Error::Invalid("exact context refused".into()))?;
    assert!(candidate.contains("1e999") && candidate.contains("-0.00"));
    println!("assertions_seconds={:.6}", begin.elapsed().as_secs_f64());
    Ok(())
}

#[test]
fn classification_declarations_refuse_ambiguous_origins_and_enum_writers() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let original: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    for (path, value) in [
        (
            "/anchored_record_groups/0/source_singleton/field",
            json!("data_classifications"),
        ),
        (
            "/anchored_record_groups/0/source_singleton/field",
            json!("message_uid"),
        ),
        (
            "/anchored_record_groups/0/collection_reference",
            Value::Null,
        ),
        (
            "/anchored_record_groups/0/collection_reference/field",
            json!("ecspect.classification"),
        ),
        (
            "/anchored_record_groups/0/collection_reference/binding",
            json!("bad..binding"),
        ),
        (
            "/anchored_record_groups/0/source_singleton/reference/field",
            json!("ecspect.classification_sources.list_refs"),
        ),
        (
            "/anchored_record_groups/0/enumerations/0/source_label_field",
            json!("uid"),
        ),
        (
            "/anchored_record_groups/0/enumerations/0/target_path",
            json!("email.message_id"),
        ),
        (
            "/anchored_record_groups/0/enumerations/0/target_label_path",
            json!("email.ecspect.classification.job_uid"),
        ),
        (
            "/anchored_record_groups/0/enumerations/0/known_values",
            json!([]),
        ),
        (
            "/anchored_record_groups/0/enumerations/0/known_values/0/source_id",
            json!(99),
        ),
    ] {
        let mut changed = original.clone();
        *changed
            .pointer_mut(path)
            .ok_or_else(|| Error::Invalid("declaration pointer".into()))? = value;
        let nickel = format!(
            "std.deserialize 'Json {}",
            serde_json::to_string(&serde_json::to_string(&changed)?)?
        );
        assert!(
            ConversionPlan::compile(&catalogue, nickel.as_bytes()).is_err(),
            "{path}"
        );
    }
    // A plausible name is insufficient: it must resolve to the exact native collection binding.
    let mut changed = original;
    changed["anchored_record_groups"][0]["collection_reference"]["binding"] =
        json!("email_classification_source_occurrence_refs");
    let nickel = format!(
        "std.deserialize 'Json {}",
        serde_json::to_string(&serde_json::to_string(&changed)?)?
    );
    assert!(ConversionPlan::compile(&catalogue, nickel.as_bytes()).is_err());
    Ok(())
}

#[test]
fn classification_details_preserve_scalar_owners_and_ordered_statuses() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.email_activity.classifications",
    )?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/source.json"
    ))?;
    let context: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/context.json"
    ))?;
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/expected.json"
    ))?;
    for id in [1, 2, 3, 4, 5, 0, 99] {
        let mut src = source.clone();
        src["activity_id"] = json!(id);
        let mut ctx = context.clone();
        activity(&mut ctx, id);
        let mut want = expected.clone();
        activity(&mut want, id);
        for (pointer, index, kind, statuses) in [
            (
                "/email/data_classification",
                0,
                "pii",
                json!(["checked", "", "checked", "pii\n✓"]),
            ),
            ("/email/data_classifications/0", 1, "financial", json!([])),
            (
                "/email/data_classifications/1",
                2,
                "security",
                json!(["different"]),
            ),
        ] {
            let record = src
                .pointer_mut(pointer)
                .ok_or_else(|| Error::Invalid("source fixture".into()))?;
            record["classifier_details"] =
                json!({"name":"Classifier", "type":kind, "uid":"classifier-01"});
            record["status_details"] = statuses.clone();
            let target = &mut want["email"]["ecspect"]["classification"][index];
            target["classifier_name"] = json!("Classifier");
            target["classifier_type"] = json!(kind);
            target["classifier_uid"] = json!("classifier-01");
            target["status_details"] = statuses;
        }
        let (got, report) = run(&plan, &src, &ctx)?;
        assert_eq!(got, Some(want.clone()), "{report}");
        assert_eq!(
            report["anchored_record_groups"][0]["unconverted_source_paths"],
            json!([])
        );
        let pairs = report["anchored_record_groups"][0]["records"][0]["fields"]
            .as_array()
            .ok_or_else(|| Error::Invalid("report fields".into()))?;
        assert!(pairs.contains(&json!({"source":"/email/data_classification/classifier_details/type", "target":"/email/ecspect/classification/0/classifier_type"})));
        assert_eq!(run(&plan, &src, &want)?.0, Some(want.clone()));
        for (field, value) in [
            ("classifier_details", Value::Null),
            ("classifier_details", json!([])),
            ("classifier_details", json!({})),
            ("classifier_details", json!({"name":"missing type"})),
            ("classifier_details", json!({"type":7})),
            ("classifier_details", json!({"type":"pii", "uid":false})),
            ("status_details", Value::Null),
            ("status_details", json!("scalar")),
            ("status_details", json!(["valid", null])),
            ("status_details", json!([1])),
            ("status_details", json!([[]])),
        ] {
            let mut bad = src.clone();
            bad["email"]["data_classifications"][1][field] = value;
            let (got, report) = run(&plan, &bad, &ctx)?;
            assert!(got.is_none(), "{field}: {report}");
            assert_eq!(report["refusal"], "source_value");
        }
        let mut unknown = src.clone();
        unknown["email"]["data_classification"]["classifier_details"]["future/key~"] =
            json!({"kept":"raw"});
        let (got, report) = run(&plan, &unknown, &ctx)?;
        assert_eq!(got, Some(want));
        assert_eq!(
            report["anchored_record_groups"][0]["unconverted_source_paths"],
            json!(["/email/data_classification/classifier_details/future~1key~0"])
        );
    }
    for details in [json!(vec!["x"; 4097]), json!(["x".repeat(600_000)])] {
        let mut src = source.clone();
        src["email"]["data_classification"]["status_details"] = details;
        assert!(serde_json::to_vec(&src)?.len() < 1024 * 1024);
        let (got, report) = run(&plan, &src, &context)?;
        assert!(got.is_none());
        assert_eq!(report["refusal"], "output_limit");
    }
    let mut oversized = source;
    oversized["email"]["data_classification"]["status_details"] = json!(["x".repeat(1024 * 1024)]);
    assert!(run(&plan, &oversized, &context).is_err());
    Ok(())
}

#[test]
fn classification_integer_members_preserve_exact_values_and_refuse_bad_domains() -> Result<(), Error>
{
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.email_activity.classifications",
    )?;
    let source: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/source.json"
    ))?;
    let context: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/context.json"
    ))?;
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/expected.json"
    ))?;
    let encode = |source: &Value, size: &str, total: &str| -> Result<String, Error> {
        let mut src = source.clone();
        for pointer in [
            "/email/data_classification",
            "/email/data_classifications/0",
            "/email/data_classifications/1",
        ] {
            let record = src
                .pointer_mut(pointer)
                .ok_or_else(|| Error::Invalid("integer fixture".into()))?;
            record["size"] = json!("SIZE_TOKEN");
            record["total"] = json!("TOTAL_TOKEN");
        }
        let raw = serde_json::to_string(&src)?;
        assert_eq!(raw.matches("\"SIZE_TOKEN\"").count(), 3);
        assert_eq!(raw.matches("\"TOTAL_TOKEN\"").count(), 3);
        Ok(raw
            .replace("\"SIZE_TOKEN\"", size)
            .replace("\"TOTAL_TOKEN\"", total))
    };
    for id in [1, 2, 3, 4, 5, 0, 99] {
        let mut src = source.clone();
        src["activity_id"] = json!(id);
        let mut ctx = context.clone();
        activity(&mut ctx, id);
        let mut base = expected.clone();
        activity(&mut base, id);
        let bytes = serde_json::to_vec(&ctx)?;
        for (size, total, want_size, want_total, decimal) in [
            ("0", "0", 0_i64, Some(0_i64), None),
            (
                "9007199254740993",
                "9007199254740993",
                9_007_199_254_740_993,
                Some(9_007_199_254_740_993),
                None,
            ),
            (
                "9223372036854775807",
                "9223372036854775807",
                i64::MAX,
                Some(i64::MAX),
                None,
            ),
            (
                "-9223372036854775808",
                "-9223372036854775808",
                i64::MIN,
                Some(i64::MIN),
                None,
            ),
            (
                "42.000",
                "9223372036854775808",
                42,
                None,
                Some("9223372036854775808"),
            ),
            (
                "-1",
                "-9223372036854775809",
                -1,
                None,
                Some("-9223372036854775809"),
            ),
            ("1e2", "1e20", 100, None, Some("100000000000000000000")),
            ("-0.0", "-0.000e300", 0, Some(0), None),
        ] {
            let raw = encode(&src, size, total)?;
            let out = plan.project(raw.as_bytes(), &bytes)?;
            assert_eq!(out.original, raw.as_bytes());
            assert_eq!(out.context, bytes);
            let mut want = base.clone();
            for index in 0..3 {
                let record = &mut want["email"]["ecspect"]["classification"][index];
                record["classified_size"] = json!(want_size);
                if let Some(total) = want_total {
                    record["entity_count"] = json!(total);
                }
                if let Some(total) = decimal {
                    record["entity_count_decimal"] = json!(total);
                }
            }
            let got: Option<Value> = out
                .candidate
                .as_deref()
                .map(serde_json::from_str)
                .transpose()?;
            assert_eq!(
                got,
                Some(want.clone()),
                "{}",
                serde_json::to_string(&out.report)?
            );
            assert!(!out.report.complete_source_conversion);
            assert!(
                out.report
                    .target_validation
                    .as_ref()
                    .is_some_and(|v| v.structure_valid())
            );
            let report = serde_json::to_value(out.report)?;
            assert_eq!(
                report["anchored_record_groups"][0]["unconverted_source_paths"],
                json!([])
            );
            let pairs = report["anchored_record_groups"][0]["records"][0]["fields"]
                .as_array()
                .ok_or_else(|| Error::Invalid("integer pairs".into()))?;
            assert!(pairs.contains(&json!({"source":"/email/data_classification/total","target":format!("/email/ecspect/classification/0/{}",if decimal.is_some(){"entity_count_decimal"}else{"entity_count"})})));
            let replay_bytes = serde_json::to_vec(&want)?;
            let replay = plan.project(raw.as_bytes(), &replay_bytes)?;
            assert_eq!(
                replay
                    .candidate
                    .as_deref()
                    .map(serde_json::from_str::<Value>)
                    .transpose()?,
                Some(want.clone())
            );
            let record = &mut want["email"]["ecspect"]["classification"][0];
            if decimal.is_some() {
                record["entity_count"] = json!(0)
            } else {
                record["entity_count_decimal"] = json!("0")
            }
            assert!(
                plan.project(raw.as_bytes(), &serde_json::to_vec(&want)?)?
                    .candidate
                    .is_none()
            );
        }
        for (size, total, reason) in [
            ("9223372036854775808", "1", "source_value"),
            ("-9223372036854775809", "1", "source_value"),
            ("1e20", "1", "source_value"),
            ("1.00000000000000000000001", "1", "source_value"),
            ("1", "1.00000000000000000000001", "source_value"),
            ("1", "1e-999999999999999999", "source_value"),
            ("null", "1", "source_value"),
            ("1", "null", "source_value"),
            ("\"1\"", "1", "source_value"),
            ("1", "true", "source_value"),
            ("1", "[]", "source_value"),
            ("1", "{}", "source_value"),
            ("1", "1e32766", "output_limit"),
            ("1", "-1e32765", "output_limit"),
            ("1", "1e999999999999999999", "output_limit"),
        ] {
            let raw = encode(&src, size, total)?;
            let out = plan.project(raw.as_bytes(), &bytes)?;
            assert!(out.candidate.is_none(), "{size} {total}");
            assert_eq!(
                serde_json::to_value(&out.report)?["refusal"],
                reason,
                "{size} {total}"
            );
            assert_eq!(out.original, raw.as_bytes());
            assert_eq!(out.context, bytes);
        }
    }
    let raw = encode(&source, "1", "1e32765")?;
    let context_bytes = serde_json::to_vec(&context)?;
    let out = plan.project(raw.as_bytes(), &context_bytes)?;
    let got: Value = serde_json::from_str(
        out.candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid("decimal boundary refused".into()))?,
    )?;
    assert_eq!(
        got["email"]["ecspect"]["classification"][0]["entity_count_decimal"],
        format!("1{}", "0".repeat(32765))
    );
    Ok(())
}
