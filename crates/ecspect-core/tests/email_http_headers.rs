//! HTTP header pairs stay ordered and attached to independently identified email.
#![forbid(unsafe_code)]
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};
fn run(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
) -> Result<(Option<Value>, Value), Error> {
    let source = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let output = plan.project(&source, &context)?;
    assert_eq!(output.original, source);
    assert_eq!(output.context, context);
    assert!(!output.report.complete_source_conversion);
    if output.candidate.is_none() {
        assert!(output.report.refusal.is_some());
    } else {
        assert!(output.report.refusal.is_none());
        assert!(
            output
                .report
                .target_validation
                .as_ref()
                .is_some_and(|v| v.structure_valid())
        );
    }
    Ok((
        output
            .candidate
            .as_deref()
            .map(serde_json::from_str)
            .transpose()?,
        serde_json::to_value(output.report)?,
    ))
}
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
        if let Some(o) = v["ecspect"].as_object_mut() {
            o.remove("class");
            o.remove("activity");
        }
        v["ecspect"]["normalization"] = json!({"unmapped":[{"source_field":"activity_id","reason":"unknown_value","source_value":id.to_string()}]});
    }
}
#[test]
fn headers_preserve_pairs_and_owner_and_refuse_conflicts() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let declaration: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-http-headers/declaration.json"
    ))?;
    let start = Instant::now();
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, "ocsf.email_activity.http_headers")?;
    let expected_groups: Vec<ecspect_core::conversion::AnchoredRecordGroup> =
        serde_json::from_value(declaration["anchored_record_groups"].clone())?;
    assert_eq!(
        serde_json::to_value(plan.anchored_record_groups())?,
        serde_json::to_value(expected_groups)?
    );
    assert_eq!(plan.identity().id, "ocsf.email_activity.http_headers");
    println!("preparation_seconds={:.6}", start.elapsed().as_secs_f64());
    let start = Instant::now();
    let source: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-http-headers/source.json"
    ))?;
    let context: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-http-headers/context.json"
    ))?;
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-http-headers/expected.json"
    ))?;
    for id in [1, 2, 3, 4, 5, 0, 99] {
        let mut src = source.clone();
        src["activity_id"] = json!(id);
        let mut ctx = context.clone();
        activity(&mut ctx, id);
        let mut want = expected.clone();
        activity(&mut want, id);
        let (got, report) = run(&plan, &src, &ctx)?;
        assert_eq!(got, Some(want.clone()), "activity {id}: {report}");
        let group = &report["anchored_record_groups"][0];
        assert_eq!(group["source"], "/email/http_headers");
        assert_eq!(group["target"], "/email/ecspect/http_headers");
        assert_eq!(group["records"].as_array().map(Vec::len), Some(3));
        assert_eq!(group["effect"], "created");
        let (got, report) = run(&plan, &src, &want)?;
        assert_eq!(got, Some(want));
        assert_eq!(
            report["anchored_record_groups"][0]["effect"],
            "already_equal"
        );
        let mut empty = src.clone();
        empty["email"]["http_headers"] = json!([]);
        let (got, report) = run(&plan, &empty, &ctx)?;
        assert_eq!(
            got.as_ref().map(|v| &v["email"]["ecspect"]["http_headers"]),
            Some(&json!([])),
            "{report}"
        );
        let mut absent = src.clone();
        if let Some(o) = absent["email"].as_object_mut() {
            o.remove("http_headers");
            o.remove("message_uid");
        }
        let (got, report) = run(&plan, &absent, &ctx)?;
        assert_eq!(got, Some(ctx.clone()));
        assert_eq!(report["anchored_record_groups"][0]["effect"], "absent");
        let mut absent_with_target = ctx.clone();
        absent_with_target["email"]["ecspect"] = json!({"http_headers": []});
        let (got, report) = run(&plan, &absent, &absent_with_target)?;
        assert!(got.is_none(), "source-less managed list accepted: {report}");
        assert_eq!(report["refusal"], "target_without_source");
        for bad in [
            Value::Null,
            json!({"name":"x","value":"y"}),
            json!([{}]),
            json!([{"name":"x"}]),
            json!([{"value":"x"}]),
            json!([{"name":7,"value":"x"}]),
            json!([{"name":"x","value":false}]),
            json!([null]),
        ] {
            let mut s = src.clone();
            s["email"]["http_headers"] = bad;
            let (got, report) = run(&plan, &s, &ctx)?;
            assert!(got.is_none(), "{report}");
            assert_eq!(report["refusal"], "source_value");
        }
        let mut wrong = ctx.clone();
        wrong["email"]["message_id"] = json!("different");
        let (got, report) = run(&plan, &src, &wrong)?;
        assert!(got.is_none());
        assert_eq!(report["refusal"], "source_context_identity");
        for bad in [
            Value::Null,
            json!([]),
            json!([{"name":"X-Trace","value":"different"}]),
        ] {
            let mut c = ctx.clone();
            c["email"]["ecspect"] = json!({"http_headers":bad});
            assert!(run(&plan, &src, &c)?.0.is_none());
        }
        let mut array = ctx.clone();
        array["email"] = json!([ctx["email"].clone()]);
        array["ecspect"]["target"]["email_source"]["message_uid_ref"] =
            json!("/email/0/message_id");
        array["ecspect"]["target"]["email_source"]["from_ref"] = json!("/email/0/from/address/0");
        let (got, report) = run(&plan, &src, &array)?;
        let got = got.ok_or_else(|| Error::Invalid(format!("array parent refused: {report}")))?;
        assert_eq!(
            got["email"][0]["ecspect"]["http_headers"],
            src["email"]["http_headers"]
        );
        assert_eq!(
            report["anchored_record_groups"][0]["target"],
            "/email/0/ecspect/http_headers"
        );
    }
    // The primary and an embedded email remain separate, even when names repeat.
    let mut multiple = context.clone();
    let mut other = context["email"].clone();
    other["message_id"] = json!("other-message");
    other["ecspect"] = json!({"context":{"role":"source_email"},"source":{"context":"osint","parent_ref":"/threat/indicator","from_ref":"/email/0/from/address/0"},"http_headers":[{"name":"X-Trace","value":"unrelated"}]});
    multiple["email"] = json!([other.clone(), context["email"].clone()]);
    multiple["ecspect"]["target"]["email_source"]["message_uid_ref"] = json!("/email/1/message_id");
    multiple["ecspect"]["target"]["email_source"]["from_ref"] = json!("/email/1/from/address/0");
    multiple["threat"] = json!({"indicator":{"type":"email-addr","email":{"address":"other@example.test"},"ecspect":{"indicator":{"email_ref":"/email/0/ecspect/source"}}}});
    let (got, report) = run(&plan, &source, &multiple)?;
    let got = got.ok_or_else(|| Error::Invalid(format!("two-owner fixture refused: {report}")))?;
    assert_eq!(got["email"][0], other);
    assert_eq!(
        got["email"][1]["ecspect"]["http_headers"],
        source["email"]["http_headers"]
    );
    let mut absent = source.clone();
    if let Some(o) = absent["email"].as_object_mut() {
        o.remove("http_headers");
        o.remove("message_uid");
    }
    assert_eq!(run(&plan, &absent, &multiple)?.0, Some(multiple.clone()));
    // An identity terminal may be absent while a source-less managed list exists.
    for value in [
        Value::Null,
        json!([]),
        source["email"]["http_headers"].clone(),
    ] {
        let mut c = context.clone();
        c["email"]["ecspect"] = json!({"http_headers":value});
        if let Some(o) = c["email"].as_object_mut() {
            o.remove("message_id");
        }
        let (got, report) = run(&plan, &absent, &c)?;
        assert!(got.is_none());
        assert_eq!(report["refusal"], "target_without_source");
    }
    for value in [Value::Null, json!(""), json!(" "), json!(42)] {
        let mut s = source.clone();
        s["email"]["message_uid"] = value;
        let (got, report) = run(&plan, &s, &context)?;
        assert!(got.is_none());
        assert_eq!(report["refusal"], "source_context_identity");
    }
    let mut missing = context.clone();
    missing["ecspect"]["target"]["email_source"]["message_uid_ref"] = json!("/email/from");
    assert!(run(&plan, &source, &missing)?.0.is_none());
    let mut two_primary = context.clone();
    two_primary["email"] = json!([context["email"].clone(), expected["email"].clone()]);
    two_primary["ecspect"]["target"]["email_source"]["message_uid_ref"] =
        json!("/email/0/message_id");
    two_primary["ecspect"]["target"]["email_source"]["from_ref"] = json!("/email/0/from/address/0");
    assert!(run(&plan, &absent, &two_primary)?.0.is_none());
    let mut many = source.clone();
    many["email"]["http_headers"] = json!(vec![json!({"name":"x","value":"y"}); 256]);
    let (got, report) = run(&plan, &many, &context)?;
    assert!(got.is_some(), "{report}");
    let mut bytes = source.clone();
    bytes["email"]["http_headers"] = json!([{"name":"x","value":"v".repeat(600000)}]);
    let (got, report) = run(&plan, &bytes, &context)?;
    assert!(got.is_none());
    assert_eq!(report["refusal"], "output_limit");
    let mut large = source.clone();
    large["email"]["http_headers"] = json!(vec![json!({"name":"x", "value":"y"}); 4097]);
    let (got, report) = run(&plan, &large, &context)?;
    assert!(got.is_none());
    assert_eq!(report["refusal"], "output_limit");
    let mut unknown = source.clone();
    unknown["email"]["http_headers"][0]["other/key"] = json!("preserved in source");
    let (got, report) = run(&plan, &unknown, &context)?;
    assert_eq!(got, Some(expected.clone()));
    assert_eq!(
        report["anchored_record_groups"][0]["unconverted_source_paths"],
        json!(["/email/http_headers/0/other~1key"])
    );
    let mut encoded = serde_json::to_string(&context)?;
    encoded.pop();
    encoded.push_str(r#", "opaque":{"wide":1e999,"negative_zero":-0.00}}"#);
    let raw = serde_json::to_vec(&source)?;
    let output = plan.project(&raw, encoded.as_bytes())?;
    let candidate = output
        .candidate
        .ok_or_else(|| Error::Invalid("exact number preservation failed".into()))?;
    let parsed = ecspect_core::raw_document::RawDocument::parse(candidate.as_bytes())?;
    let opaque = parsed
        .root()
        .get("opaque")
        .ok_or_else(|| Error::Invalid("opaque lost".into()))?;
    assert_eq!(
        opaque.get("wide").and_then(|v| v.number_token()),
        Some("1e999")
    );
    assert_eq!(
        opaque.get("negative_zero").and_then(|v| v.number_token()),
        Some("-0.00")
    );
    println!("assertions_seconds={:.6}", start.elapsed().as_secs_f64());
    Ok(())
}

#[test]
fn header_declarations_reject_ambiguous_writers_and_unbounded_shapes() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let original: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-http-headers/declaration.json"
    ))?;
    let mut cases = Vec::new();
    for (pointer, value) in [
        ("/anchored_record_groups/0/fields", json!([])),
        ("/anchored_record_groups/0/source_path", json!("email..x")),
        (
            "/anchored_record_groups/0/source_collection",
            json!("message_uid"),
        ),
        (
            "/anchored_record_groups/0/target_collection",
            json!("../headers"),
        ),
        (
            "/anchored_record_groups/0/identity_link/field",
            json!("from.address"),
        ),
        ("/anchored_record_groups/0/fields/1/source", json!("name")),
        ("/anchored_record_groups/0/fields/1/target", json!("name")),
    ] {
        let mut d = original.clone();
        *d.pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid("fixture pointer".into()))? = value;
        cases.push(d);
    }
    let mut d = original.clone();
    d["anchored_record_groups"][0]["fields"][0]["source_encoding"] = json!({"kind":"text_array"});
    cases.push(d);
    let mut d = original.clone();
    d["anchored_record_groups"][0]["fields"] =
        json!(vec![json!({"source":"name","target":"name"}); 33]);
    cases.push(d);
    let mut d = original.clone();
    let mut duplicate = d["anchored_record_groups"][0].clone();
    duplicate["id"] = json!("another");
    d["anchored_record_groups"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("groups".into()))?
        .push(duplicate);
    cases.push(d);
    let mut d = original.clone();
    d["routes"][0]["context"] =
        json!([{"path":"email.ecspect.http_headers","predicate":"nonempty_text"}]);
    cases.push(d);
    for (i, declaration) in cases.iter().enumerate() {
        let nickel = format!(
            "std.deserialize 'Json {}",
            serde_json::to_string(&serde_json::to_string(declaration)?)?
        );
        let result = ConversionPlan::compile(&catalogue, nickel.as_bytes());
        assert!(result.is_err(), "invalid declaration {i} accepted");
    }
    Ok(())
}
