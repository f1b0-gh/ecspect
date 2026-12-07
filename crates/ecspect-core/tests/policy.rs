//! Independent ordinary-policy boundaries, evaluated with one reusable plan.
use ecspect_core::{
    catalogue::Catalogue,
    conversion::{ConversionPlan, FreshRecordPreconditions},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, path::PathBuf};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|value| format!("{value:02x}"))
        .collect()
}

fn source(policy: &str) -> String {
    format!(
        "{{\"class_uid\":3005,\"activity_id\":1,\"user\":{{\"name\":\"independently-qualified-grantee\"}},\"policy\":{policy}}}"
    )
}

fn project(plan: &ConversionPlan, source: &str, context: &Value) -> Result<(Option<Value>, Value)> {
    let context = serde_json::to_vec(context)?;
    let proof = FreshRecordPreconditions {
        source_sha256: hash(source.as_bytes()),
        context_sha256: hash(&context),
    };
    let result =
        plan.project_with_evidence(source.as_bytes(), &context, &BTreeMap::new(), Some(&proof))?;
    assert_eq!(result.original, source.as_bytes());
    assert_eq!(result.context, context);
    if result.candidate.is_some() {
        assert!(
            result
                .report
                .target_validation
                .as_ref()
                .is_some_and(|v| v.structure_valid())
        );
    }
    Ok((
        result
            .candidate
            .as_deref()
            .map(serde_json::from_str)
            .transpose()?,
        serde_json::to_value(result.report)?,
    ))
}

#[test]
fn policy_presence_exact_json_false_refusals_and_distinct_groups() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/conversion/policy/fixture.json"),
    )?)?;
    let plan = ConversionPlan::compile(
        &Catalogue::load(&root)?,
        &fs::read(root.join("fixtures/conversion/policy/declaration.ncl"))?,
    )?;
    let context = &fixture["context"];
    let full = serde_json::to_string(&fixture["source"])?;
    let actual = project(&plan, &full, context)?;
    assert_eq!(actual.0.as_ref(), Some(&fixture["expected"]));
    assert_eq!(project(&plan, &full, context)?, actual);
    // Equal policy values remain distinct occurrences; no implicit identity-based reuse.
    let mut group_free = fixture["source"].clone();
    group_free["policy"]
        .as_object_mut()
        .ok_or("policy object")?
        .remove("group");
    let mut equal_policy = fixture["expected"]["rule"][1].clone();
    equal_policy["ecspect"]["definition"]
        .as_object_mut()
        .ok_or("definition object")?
        .remove("group_ref");
    let mut equal_context = context.clone();
    equal_context["rule"] = equal_policy.clone();
    let mut equal_expected = equal_context.clone();
    equal_expected["rule"] = json!([equal_policy, equal_policy]);
    equal_expected["event"]["ecspect"] = json!({"security_control":{"policy_ref":"/rule/1"}});
    let (equal_actual, equal_report) =
        project(&plan, &serde_json::to_string(&group_free)?, &equal_context)?;
    assert_eq!(
        equal_actual.as_ref(),
        Some(&equal_expected),
        "equal policies: {equal_report}"
    );
    let cases = [
        (r#"{"name":"n"}"#, json!({"name":"n"})),
        (
            r#"{"type":"t"}"#,
            json!({"ecspect":{"definition":{"type":"t"}}}),
        ),
        (r#"{"uid":"u"}"#, json!({"id":"u"})),
        (
            r#"{"name":"n","is_applied":false}"#,
            json!({"name":"n","ecspect":{"definition":{"is_applied":false}}}),
        ),
        (
            r#"{"name":"n","is_applied":true}"#,
            json!({"name":"n","ecspect":{"definition":{"is_applied":true}}}),
        ),
        (
            r#"{"name":"n","data":null}"#,
            json!({"name":"n","ecspect":{"definition":{"data_json":"null"}}}),
        ),
        (
            r#"{"name":"n","data":[false,"x",null]}"#,
            json!({"name":"n","ecspect":{"definition":{"data_json":"[false,\"x\",null]"}}}),
        ),
        (
            r#"{"name":"n","data":{"n":18446744073709551616,"v":1.2300}}"#,
            json!({"name":"n","ecspect":{"definition":{"data_json":"{\"n\":18446744073709551616,\"v\":1.2300}"}}}),
        ),
        (
            r#"{"name":"n","data":-0.0}"#,
            json!({"name":"n","ecspect":{"definition":{"data_json":"-0.0"}}}),
        ),
        (
            r#"{"name":"n","data":"json text"}"#,
            json!({"name":"n","ecspect":{"definition":{"data_json":"\"json text\""}}}),
        ),
    ];
    for (input, mut rule) in cases {
        rule["ecspect"]["analytic"]["context"] = json!("generating_policy");
        let mut expected = context.clone();
        expected["rule"] = json!([context["rule"], rule]);
        expected["event"]["ecspect"] = json!({"security_control":{"policy_ref":"/rule/1"}});
        let (actual, report) = project(&plan, &source(input), context)?;
        assert_eq!(actual.as_ref(), Some(&expected), "{input}: {report}");
    }
    let invalid = [
        "null",
        "[]",
        "{}",
        r#"{"name":"n","is_applied":"false"}"#,
        r#"{"name":"n","is_applied":0}"#,
        r#"{"name":"n","is_applied":null}"#,
        r#"{"name":"n","uid_numeric":4}"#,
        r#"{"name":"n","uid":"u","uid_numeric":9223372036854775808}"#,
        r#"{"name":"n","group":{"name":"g","privileges":[1]}}"#,
        r#"{"name":"n","group":{"name":"g","uid_numeric":1}}"#,
    ];
    for input in invalid {
        let (actual, report) = project(&plan, &source(input), context)?;
        assert!(
            actual.is_none() && !report["refusal"].is_null(),
            "{input}: {report}"
        );
    }
    let oversized = format!("{{\"name\":\"n\",\"data\":\"{}\"}}", "x".repeat(65536));
    let (actual, report) = project(&plan, &source(&oversized), context)?;
    assert!(
        actual.is_none() && !report["refusal"].is_null(),
        "oversize: {report}"
    );
    let absent =
        r#"{"class_uid":3005,"activity_id":1,"user":{"name":"independently-qualified-grantee"}}"#;
    assert_eq!(project(&plan, absent, context)?.0.as_ref(), Some(context));

    let full = serde_json::to_string(&fixture["source"])?;
    let mut with_group = context.clone();
    let existing_group = fixture["expected"]["group"][0].clone();
    with_group["group"] = json!([existing_group]);
    let mut expected = fixture["expected"].clone();
    expected["rule"][1]["ecspect"]["definition"]["group_ref"] = json!("/group/1");
    expected["group"] = json!([existing_group, fixture["expected"]["group"][0]]);
    let (actual, report) = project(&plan, &full, &with_group)?;
    assert_eq!(
        actual.as_ref(),
        Some(&expected),
        "distinct equal group: {report}"
    );

    let (actual, report) = project(&plan, &full, &fixture["expected"])?;
    assert!(
        actual.is_none() && !report["refusal"].is_null(),
        "preexisting policy reference: {report}"
    );
    assert_eq!(
        project(&plan, absent, &fixture["expected"])?.0.as_ref(),
        Some(&fixture["expected"])
    );
    let (actual, report) = project(
        &plan,
        &source(r#"{"name":"n","unmapped_member":"kept"}"#),
        context,
    )?;
    assert!(
        actual.is_some(),
        "unmapped member should be reported: {report}"
    );
    assert_eq!(
        report["fresh_records"]["unconverted_source_paths"],
        json!(["/policy/unmapped_member"])
    );

    let raw_context = serde_json::to_vec(context)?;
    let stale = FreshRecordPreconditions {
        source_sha256: "0".repeat(64),
        context_sha256: hash(&raw_context),
    };
    let refused = plan.project_with_evidence(
        full.as_bytes(),
        &raw_context,
        &BTreeMap::new(),
        Some(&stale),
    )?;
    assert!(refused.candidate.is_none());
    eprintln!(
        "10 exact outputs; 11 invalid/over-limit inputs; absence; distinct equal group; existing reference conflict/absence; unmapped member; stale evidence"
    );
    Ok(())
}
