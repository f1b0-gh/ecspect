//! Independent expectations for shared IP pools and ordered source-role references.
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
    if output.candidate.is_some() {
        assert!(output.report.refusal.is_none());
        assert!(
            output
                .report
                .target_validation
                .as_ref()
                .is_some_and(|r| r.structure_valid())
        );
    } else {
        assert!(output.report.refusal.is_some());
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
fn activity(value: &mut Value, id: u64) {
    if (1..=5).contains(&id) {
        value["ecspect"]["activity"] = json!(match id {
            1 => "send",
            2 => "receive",
            3 => "scan",
            4 => "trace",
            _ => "relay",
        });
    } else {
        if let Some(o) = value["ecspect"].as_object_mut() {
            o.remove("class");
            o.remove("activity");
        }
        value["ecspect"]["normalization"] = json!({"unmapped":[{"source_field":"activity_id","reason":"unknown_value","source_value":id.to_string()}]});
    }
}
#[test]
fn originating_ip_appends_without_reindexing_and_refuses_ambiguous_or_invalid_input()
-> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let declaration: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-originating-ip/declaration.json"
    ))?;
    let nickel = format!(
        "std.deserialize 'Json {}",
        serde_json::to_string(&serde_json::to_string(&declaration)?)?
    );
    let start = Instant::now();
    let plan = ConversionPlan::compile(&Catalogue::load(&root)?, nickel.as_bytes())?;
    println!("preparation_seconds={:.6}", start.elapsed().as_secs_f64());
    let start = Instant::now();
    let source: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-originating-ip/source.json"
    ))?;
    let context: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-originating-ip/context.json"
    ))?;
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-originating-ip/expected.json"
    ))?;
    for id in [1, 2, 3, 4, 5, 0, 99] {
        let mut src = source.clone();
        src["activity_id"] = json!(id);
        let mut ctx = context.clone();
        activity(&mut ctx, id);
        let mut want = expected.clone();
        activity(&mut want, id);
        let (candidate, report) = run(&plan, &src, &ctx)?;
        assert_eq!(candidate, Some(want.clone()), "activity {id}: {report}");
        let group = &report["reference_value_groups"][0];
        assert_eq!(group["owner"], "/related");
        assert_eq!(group["identity"]["target"], "/email/message_id");
        assert_eq!(group["inserted_fields"], 1);
        assert_eq!(
            group["fields"],
            json!([{"target":"/ecspect/target/email_source/x_originating_ip_refs","effect":"created"},{"target":"/related/ip","effect":"appended"}])
        );
        let (replayed, report) = run(&plan, &src, &want)?;
        assert_eq!(replayed, Some(want));
        assert_eq!(report["reference_value_groups"][0]["inserted_fields"], 0);
        let mut empty = src.clone();
        empty["email"]["x_originating_ip"] = json!([]);
        let (candidate, _) = run(&plan, &empty, &ctx)?;
        let candidate = candidate.ok_or_else(|| Error::Invalid("empty source refused".into()))?;
        assert_eq!(candidate["related"], ctx["related"]);
        assert_eq!(
            candidate["ecspect"]["target"]["email_source"]["x_originating_ip_refs"],
            json!([])
        );
        let mut absent = src.clone();
        if let Some(o) = absent["email"].as_object_mut() {
            o.remove("x_originating_ip");
            o.remove("message_uid");
        }
        let (candidate, report) = run(&plan, &absent, &ctx)?;
        assert_eq!(candidate, Some(ctx.clone()));
        let group = &report["reference_value_groups"][0];
        assert_eq!(group["skipped"], true);
        assert!(group.get("identity").is_none());
        assert!(group.get("owner").is_none());
        let mut orphan = ctx.clone();
        orphan["ecspect"]["target"]["email_source"]["x_originating_ip_refs"] = json!([]);
        assert!(run(&plan, &absent, &orphan)?.0.is_none());
        for value in [
            Value::Null,
            json!("192.0.2.1"),
            json!([42]),
            json!(["192.0.2.999"]),
            json!(["192.0.2.1:443"]),
        ] {
            let mut wrong = src.clone();
            wrong["email"]["x_originating_ip"] = value;
            assert!(run(&plan, &wrong, &ctx)?.0.is_none());
        }
        for value in [
            Value::Null,
            json!("192.0.2.44"),
            json!(["invalid"]),
            json!([42]),
        ] {
            let mut wrong = ctx.clone();
            wrong["related"]["ip"] = value;
            assert!(run(&plan, &src, &wrong)?.0.is_none());
        }
        let mut wrong = ctx.clone();
        wrong["email"]["message_id"] = json!("different");
        assert!(run(&plan, &src, &wrong)?.0.is_none());
        let mut wrong = ctx.clone();
        wrong["related"] = json!([ctx["related"].clone(),{"ip":[]}]);
        assert!(run(&plan, &src, &wrong)?.0.is_none());
        let mut wrong = ctx.clone();
        if let Some(o) = wrong.as_object_mut() {
            o.remove("related");
        }
        assert!(run(&plan, &src, &wrong)?.0.is_none());
        let mut single = ctx.clone();
        single["related"] = json!([ctx["related"].clone()]);
        let (candidate, report) = run(&plan, &src, &single)?;
        let candidate =
            candidate.ok_or_else(|| Error::Invalid(format!("array owner refused {report}")))?;
        assert_eq!(candidate["related"][0]["ip"], expected["related"]["ip"]);
        assert_eq!(
            candidate["ecspect"]["target"]["email_source"]["x_originating_ip_refs"],
            json!(["/related/0/ip/3", "/related/0/ip/0", "/related/0/ip/3"])
        );
    }
    let mut no_pool = context.clone();
    if let Some(o) = no_pool["related"].as_object_mut() {
        o.remove("ip");
    }
    let (candidate, report) = run(&plan, &source, &no_pool)?;
    let candidate = candidate.ok_or_else(|| Error::Invalid(format!("missing leaf {report}")))?;
    assert_eq!(
        candidate["related"]["ip"],
        json!(["2001:db8::5", "192.0.2.44"])
    );
    assert_eq!(
        candidate["ecspect"]["target"]["email_source"]["x_originating_ip_refs"],
        json!(["/related/ip/0", "/related/ip/1", "/related/ip/0"])
    );
    assert_eq!(report["reference_value_groups"][0]["inserted_fields"], 2);
    // A proxy pool is outside this binding; only the untagged occurrence may change.
    let proxy = json!({"ip":["198.51.100.9"],"ecspect":{"proxy":{"context":"proxy_address","layout":"address"}}});
    let mut scoped = context.clone();
    scoped["related"] = json!([proxy.clone(), context["related"].clone()]);
    scoped["ecspect"]["target"]["network_proxy"] = json!({"primary_ref":"/related/0"});
    let (candidate, report) = run(&plan, &source, &scoped)?;
    let candidate = candidate.ok_or_else(|| Error::Invalid(format!("scoped pool {report}")))?;
    assert_eq!(candidate["related"][0], proxy);
    assert_eq!(
        candidate["ecspect"]["target"]["email_source"]["x_originating_ip_refs"],
        json!(["/related/1/ip/3", "/related/1/ip/0", "/related/1/ip/3"])
    );
    scoped["related"] = json!([proxy.clone()]);
    let (candidate, report) = run(&plan, &source, &scoped)?;
    assert!(candidate.is_none());
    assert_eq!(report["refusal"], "association");
    assert!(report["target_validation"].is_null());
    // All owners are outside the originating-IP binding. Measure the largest
    // admitted selector population without timing assertions on shared CI hosts.
    for count in [1, 64, 512, 4096] {
        scoped["related"] = json!(vec![proxy.clone(); count]);
        let start = Instant::now();
        let (candidate, report) = run(&plan, &source, &scoped)?;
        println!(
            "ineligible_owners={count} seconds={:.6}",
            start.elapsed().as_secs_f64()
        );
        assert!(candidate.is_none());
        assert_eq!(report["refusal"], "association");
        assert!(report["target_validation"].is_null());
    }
    let mut conflicting = expected.clone();
    conflicting["ecspect"]["target"]["email_source"]["x_originating_ip_refs"] =
        json!(["/related/ip/0"]);
    assert!(run(&plan, &source, &conflicting)?.0.is_none());
    let mut large = source.clone();
    large["email"]["x_originating_ip"] = json!(vec!["192.0.2.44"; 40000]);
    let (candidate, report) = run(&plan, &large, &context)?;
    assert!(candidate.is_none());
    assert_eq!(report["refusal"], "output_limit");
    // The append renderer must retain the source tokens of unrelated numbers.
    let mut supplied = serde_json::to_string(&context)?;
    supplied.pop();
    supplied.push_str(r#", "opaque":{"wide":1e999,"negative_zero":-0.00}}"#);
    let raw = serde_json::to_vec(&source)?;
    let output = plan.project(&raw, supplied.as_bytes())?;
    let candidate = output
        .candidate
        .ok_or_else(|| Error::Invalid("exact number append failed".into()))?;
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
    println!(
        "activities=7 shared_pool_matrix_passed assertions_seconds={:.6}",
        start.elapsed().as_secs_f64()
    );
    Ok(())
}
