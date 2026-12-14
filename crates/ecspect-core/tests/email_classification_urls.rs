//! Classification job URLs retain their literal values and explicit native references.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};

fn declaration() -> Result<Value, Error> {
    let mut v: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    v["anchored_record_groups"][0]["children"] = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/children.json"
    ))?;
    v["anchored_record_groups"][0]["urls"] = json!([{
        "source":"src_url", "reference":"job_url_ref",
        "binding":"embedded_email_classification_job_url"
    }]);
    let linked: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/linked-declarations.json"
    ))?;
    v["anchored_record_groups"][0]["linked_records"] = json!([linked["policy"]]);
    v["anchored_record_groups"][0]["children"][0]["linked_records"] = json!([linked["rule"]]);
    v["anchored_record_groups"][0]["meaning"] = json!(
        "Declared classification facts, exact integers, typed discoveries and occurrences, literal job URL references and linked policy, group and rule records. Preserves each owner and both singleton/list origins, and reports unconverted members."
    );
    Ok(v)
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
        if let Some(m) = v["ecspect"].as_object_mut() {
            m.remove("class");
            m.remove("activity");
        }
        v["ecspect"]["normalization"] = json!({"unmapped":[{
            "source_field":"activity_id","reason":"unknown_value","source_value":id.to_string()
        }]});
    }
}
fn project(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
) -> Result<(Option<Value>, Value), Error> {
    let raw = serde_json::to_vec(source)?;
    let context = serde_json::to_vec(context)?;
    let out = plan.project(&raw, &context)?;
    assert_eq!(out.original, raw);
    assert_eq!(out.context, context);
    assert!(!out.report.complete_source_conversion);
    if out.candidate.is_some() {
        assert!(
            out.report
                .target_validation
                .as_ref()
                .is_some_and(|r| r.structure_valid())
        );
    }
    Ok((
        out.candidate
            .as_deref()
            .map(serde_json::from_str)
            .transpose()?,
        serde_json::to_value(&out.report)?,
    ))
}
#[test]
fn classification_job_urls_append_without_relocating_existing_occurrences() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let spec = declaration()?;
    let start = Instant::now();
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.email_activity.classifications",
    )?;
    let groups: Vec<ecspect_core::conversion::AnchoredRecordGroup> =
        serde_json::from_value(spec["anchored_record_groups"].clone())?;
    assert_eq!(
        serde_json::to_value(plan.anchored_record_groups())?,
        serde_json::to_value(groups)?
    );
    eprintln!("preparation_seconds={:.3}", start.elapsed().as_secs_f64());
    let start = Instant::now();
    let mut source: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/source.json"
    ))?;
    let context: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/context.json"
    ))?;
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/expected.json"
    ))?;
    let a = "https://example.test/job/a?x=1&x=2";
    let b = "https://example.test/job/%62#details";
    source["email"]["data_classification"]["src_url"] = json!(a);
    source["email"]["data_classifications"][0]["src_url"] = json!(b);
    source["email"]["data_classifications"][1]["src_url"] = json!(a);
    let carriers = json!([
        {"original":a,"ecspect":{"context":{"role":"observed_original_url"}}},
        {"original":b,"ecspect":{"context":{"role":"observed_original_url"}}}
    ]);
    for id in [1, 2, 3, 4, 5, 0, 99] {
        let mut src = source.clone();
        src["activity_id"] = json!(id);
        let mut ctx = context.clone();
        activity(&mut ctx, id);
        let mut want = expected.clone();
        activity(&mut want, id);
        want["url"] = carriers.clone();
        for (i, n) in [0, 1, 0].into_iter().enumerate() {
            want["email"]["ecspect"]["classification"][i]["job_url_ref"] =
                json!(format!("/url/{n}/original"));
        }
        let (got, report) = project(&plan, &src, &ctx)?;
        assert_eq!(got, Some(want.clone()), "{report}");
        assert_eq!(project(&plan, &src, &want)?.0, Some(want.clone()));
        let mut conflict = want.clone();
        conflict["email"]["ecspect"]["classification"][0]["job_url_ref"] = json!("/url/1/original");
        assert!(project(&plan, &src, &conflict)?.0.is_none());
        let prior = json!({"original":a,"ecspect":{"context":{"role":"source_url"}},"full":"https://unrelated.test/","port":443,"extra_exact":9007199254740993u64});
        let mut ctx = ctx.clone();
        ctx["url"] = json!([prior.clone()]);
        want["url"] = json!([prior, carriers[0].clone(), carriers[1].clone()]);
        for (i, n) in [1, 2, 1].into_iter().enumerate() {
            want["email"]["ecspect"]["classification"][i]["job_url_ref"] =
                json!(format!("/url/{n}/original"));
        }
        let (got, report) = project(&plan, &src, &ctx)?;
        assert_eq!(got, Some(want.clone()), "{report}");
        assert_eq!(project(&plan, &src, &want)?.0, Some(want));
    }
    let mut duplicates = context.clone();
    duplicates["url"] = json!([{"original":a,"port":80},{"original":a,"port":81}]);
    let mut wanted = expected.clone();
    wanted["url"] = json!([
        duplicates["url"][0].clone(),
        duplicates["url"][1].clone(),
        carriers[1].clone()
    ]);
    for (i, n) in [0, 2, 0].into_iter().enumerate() {
        wanted["email"]["ecspect"]["classification"][i]["job_url_ref"] =
            json!(format!("/url/{n}/original"));
    }
    let (got, report) = project(&plan, &source, &duplicates)?;
    assert_eq!(got, Some(wanted.clone()), "{report}");
    assert_eq!(project(&plan, &source, &wanted)?.0, Some(wanted));
    let mut wrong_identity = source.clone();
    wrong_identity["email"]["message_uid"] = json!("other-message");
    assert!(project(&plan, &wrong_identity, &context)?.0.is_none());
    for pool in [
        Value::Null,
        json!("url"),
        json!([null]),
        json!([[{"original":a}]]),
    ] {
        let mut invalid = context.clone();
        invalid["url"] = pool;
        assert!(project(&plan, &source, &invalid)?.0.is_none());
    }
    let mut ctx = context.clone();
    ctx["url"] = json!({"original":a});
    assert!(project(&plan, &source, &ctx)?.0.is_none());
    let mut same = source.clone();
    same["email"]["data_classifications"][0]["src_url"] = json!(a);
    let mut want = expected.clone();
    want["url"] = ctx["url"].clone();
    for i in 0..3 {
        want["email"]["ecspect"]["classification"][i]["job_url_ref"] = json!("/url/original");
    }
    let (got, report) = project(&plan, &same, &ctx)?;
    assert_eq!(got, Some(want), "{report}");
    for bad in [Value::Null, json!(42), json!([a])] {
        let mut src = source.clone();
        src["email"]["data_classification"]["src_url"] = bad;
        let (got, report) = project(&plan, &src, &context)?;
        assert!(got.is_none());
        assert_eq!(report["refusal"], "source_value");
    }
    let mut large = source.clone();
    large["email"]["data_classification"]["src_url"] = json!("x".repeat(600_000));
    let (got, report) = project(&plan, &large, &context)?;
    assert!(got.is_none());
    assert_eq!(report["refusal"], "output_limit");
    eprintln!("assertion_seconds={:.3}", start.elapsed().as_secs_f64());
    Ok(())
}
