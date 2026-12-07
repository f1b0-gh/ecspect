//! Source-owned policies, groups and rules preserve identity and association on replay.
use ecspect_core::{
    Error, catalogue::Catalogue, conversion::ConversionPlan, raw_document::RawDocument,
};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};

fn fixture(name: &str) -> Result<Value, Error> {
    let text = match name {
        "source" => {
            include_str!("../../../fixtures/conversion/email-classification/linked-source.json")
        }
        "expected" => {
            include_str!("../../../fixtures/conversion/email-classification/linked-expected.json")
        }
        "context" => include_str!("../../../fixtures/conversion/email-classification/context.json"),
        _ => return Err(Error::Invalid("fixture name".into())),
    };
    Ok(serde_json::from_str(text)?)
}
fn declaration() -> Result<Value, Error> {
    let mut v: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    let linked: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/linked-declarations.json"
    ))?;
    v["anchored_record_groups"][0]["children"] = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/children.json"
    ))?;
    v["anchored_record_groups"][0]["linked_records"] = json!([linked["policy"]]);
    v["anchored_record_groups"][0]["children"][0]["linked_records"] = json!([linked["rule"]]);
    Ok(v)
}
fn plan() -> Result<ConversionPlan, Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let start = Instant::now();
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.email_activity.classifications",
    )?;
    eprintln!("preparation_seconds={:.3}", start.elapsed().as_secs_f64());
    Ok(plan)
}
fn project(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
) -> Result<(Option<Value>, Value), Error> {
    let raw = serde_json::to_vec(source)?;
    let ctx = serde_json::to_vec(context)?;
    let out = plan.project(&raw, &ctx)?;
    assert_eq!(out.original, raw);
    assert_eq!(out.context, ctx);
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
fn remove(value: &mut Value, key: &str) -> Result<(), Error> {
    value
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture object".into()))?
        .remove(key);
    Ok(())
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
        v["ecspect"]["normalization"] = json!({"unmapped":[{"source_field":"activity_id","reason":"unknown_value","source_value":id.to_string()}]});
    }
}
#[test]
fn linked_native_records_preserve_occurrences_replay_and_exact_values() -> Result<(), Error> {
    let plan = plan()?;
    let source = fixture("source")?;
    let context = fixture("context")?;
    let expected = fixture("expected")?;
    for id in [1, 2, 3, 4, 5, 0, 99] {
        let mut src = source.clone();
        src["activity_id"] = json!(id);
        let mut ctx = context.clone();
        activity(&mut ctx, id);
        let mut want = expected.clone();
        activity(&mut want, id);
        let (got, report) = project(&plan, &src, &ctx)?;
        assert_eq!(got, Some(want.clone()), "{report}");
        assert_eq!(project(&plan, &src, &want)?.0, Some(want));
        let report = serde_json::to_string(&report)?;
        assert!(report.contains("/email/data_classification/policy/vendor_hint"));
        assert!(report.contains("/email/data_classifications/0/policy/vendor_hint"));
        assert!(report.contains("/entity/target/0"));
        assert!(report.contains("/group/1"));
        assert!(report.contains("/rule/1"));
    }
    // The original native link identifies a same-pool rule even before its role is filled.
    let mut untagged = expected.clone();
    remove(&mut untagged["rule"][0]["ecspect"], "analytic")?;
    let (got, report) = project(&plan, &source, &untagged)?;
    assert_eq!(got, Some(expected.clone()), "additive rule role: {report}");
    // Shared native identities are legitimate only when explicit original links prove them.
    for (table, endpoint, destination, source_conflict) in [
        (
            "email_classification_policy_link",
            "policy_ref",
            "/entity/target/0",
            "/email/data_classifications/0/policy/version",
        ),
        (
            "classification_policy_group_link",
            "group_ref",
            "/group/0",
            "/email/data_classifications/0/policy/group/name",
        ),
        (
            "email_discovery_rule_link",
            "rule_ref",
            "/rule/0",
            "/email/data_classification/discovery_details/1/rule/category",
        ),
    ] {
        let mut shared = expected.clone();
        shared["ecspect"]["target"][table][1][endpoint] = json!(destination);
        let (got, report) = project(&plan, &source, &shared)?;
        assert_eq!(
            got,
            Some(shared.clone()),
            "explicit shared identity: {table}: {report}"
        );
        let mut conflict = source.clone();
        *conflict
            .pointer_mut(source_conflict)
            .ok_or_else(|| Error::Invalid(source_conflict.into()))? =
            json!("conflicting source value");
        assert!(project(&plan, &conflict, &shared)?.0.is_none(), "{table}");
    }
    // Equal unlinked existing records are not identity evidence: preserve and append.
    let mut ctx = context.clone();
    ctx["entity"] = json!({"target":[expected["entity"]["target"][0]]});
    ctx["group"] = json!([expected["group"][0]]);
    ctx["rule"] = json!([expected["rule"][0]]);
    let prior_group_link = json!({"policy_ref":"/entity/target/0","group_ref":"/group/0"});
    ctx["ecspect"]["target"]["classification_policy_group_link"] = json!([prior_group_link]);
    let mut want = expected.clone();
    want["entity"]["target"] = json!([
        expected["entity"]["target"][0],
        expected["entity"]["target"][0],
        expected["entity"]["target"][1]
    ]);
    want["group"] = json!([
        expected["group"][0],
        expected["group"][0],
        expected["group"][1]
    ]);
    want["rule"] = json!([
        expected["rule"][0],
        expected["rule"][0],
        expected["rule"][1]
    ]);
    for i in 0..2 {
        want["ecspect"]["target"]["email_classification_policy_link"][i]["policy_ref"] =
            json!(format!("/entity/target/{}", i + 1));
        want["ecspect"]["target"]["classification_policy_group_link"][i]["policy_ref"] =
            json!(format!("/entity/target/{}", i + 1));
        want["ecspect"]["target"]["classification_policy_group_link"][i]["group_ref"] =
            json!(format!("/group/{}", i + 1));
        want["ecspect"]["target"]["email_discovery_rule_link"][i]["rule_ref"] =
            json!(format!("/rule/{}", i + 1));
    }
    let generated_links = want["ecspect"]["target"]["classification_policy_group_link"].clone();
    want["ecspect"]["target"]["classification_policy_group_link"] =
        json!([prior_group_link, generated_links[0], generated_links[1]]);
    let (got, report) = project(&plan, &source, &ctx)?;
    assert_eq!(got, Some(want.clone()), "{report}");
    assert_eq!(project(&plan, &source, &want)?.0, Some(want));
    // UID and alternate UID meanings remain distinct for every admitted layout.
    for (uid, alt, num, ids, layout) in [
        (true, false, false, json!(["group-1"]), Some("producer")),
        (false, true, false, json!(["group-alt"]), Some("alternate")),
        (
            true,
            true,
            false,
            json!(["group-1", "group-alt"]),
            Some("producer_alternate"),
        ),
        (
            true,
            false,
            true,
            json!(["group-1", "-9223372036854775808"]),
            Some("producer_numeric"),
        ),
        (false, false, false, Value::Null, None),
    ] {
        let mut src = source.clone();
        let group = &mut src["email"]["data_classification"]["policy"]["group"];
        for (key, present) in [("uid", uid), ("uid_alt", alt), ("uid_numeric", num)] {
            if !present {
                remove(group, key)?;
            }
        }
        let mut want = expected.clone();
        if let Some(layout) = layout {
            want["group"][0]["id"] = ids;
            want["group"][0]["ecspect"]["identity"]["layout"] = json!(layout);
        } else {
            remove(&mut want["group"][0], "id")?;
            remove(&mut want["group"][0]["ecspect"], "identity")?;
        }
        let (got, report) = project(&plan, &src, &context)?;
        assert_eq!(got, Some(want), "{report}");
    }
    let mut src = source.clone();
    src["email"]["data_classification"]["policy"]["group"]["privileges"] = json!([]);
    src["email"]["data_classification"]["policy"]["data"] = Value::Null;
    let mut want = expected.clone();
    want["group"][0]["ecspect"]["group"]["privileges"] = json!([]);
    want["entity"]["target"][0]["ecspect"]["policy"]["data_json"] = json!("null");
    let (got, report) = project(&plan, &src, &context)?;
    assert_eq!(got, Some(want), "{report}");
    let mut src = source.clone();
    remove(
        &mut src["email"]["data_classification"]["policy"]["group"],
        "privileges",
    )?;
    remove(
        &mut src["email"]["data_classification"]["discovery_details"][0]["rule"],
        "uid_numeric",
    )?;
    let mut want = expected.clone();
    remove(&mut want["group"][0]["ecspect"]["group"], "privileges")?;
    remove(
        &mut want["group"][0]["ecspect"]["group"],
        "privilege_layout",
    )?;
    want["rule"][0]["id"] = json!("rule-1");
    remove(
        &mut want["rule"][0]["ecspect"]["definition"],
        "identity_layout",
    )?;
    let (got, report) = project(&plan, &src, &context)?;
    assert_eq!(got, Some(want), "{report}");
    // Unmanaged target metadata survives a replay of managed values.
    let mut enriched = expected.clone();
    enriched["entity"]["target"][0]["vendor_evidence"] = json!({"exact":9007199254740993u64});
    assert_eq!(project(&plan, &source, &enriched)?.0, Some(enriched));
    let raw = serde_json::to_string(&source)?.replace("9007199254740993", "9.007199254740993e15");
    let ctx = serde_json::to_vec(&context)?;
    let out = plan.project(raw.as_bytes(), &ctx)?;
    let candidate = out
        .candidate
        .ok_or_else(|| Error::Invalid(format!("{:?}", out.report.refusal)))?;
    let parsed = RawDocument::parse(candidate.as_bytes())?;
    let record = parsed
        .root()
        .get("entity")
        .and_then(|n| n.get("target"))
        .and_then(|n| n.items())
        .and_then(|mut n| n.next())
        .ok_or_else(|| Error::Invalid("policy target missing".into()))?;
    let target = record
        .get("raw")
        .and_then(|n| n.get("uid_numeric"))
        .ok_or_else(|| Error::Invalid("numeric field missing".into()))?;
    assert_eq!(target.number_token(), Some("9.007199254740993e15"));
    let opaque = record
        .get("ecspect")
        .and_then(|n| n.get("policy"))
        .and_then(|n| n.get("data_json"))
        .and_then(|n| n.string())
        .ok_or_else(|| Error::Invalid("opaque JSON missing".into()))?;
    assert!(opaque.contains("9.007199254740993e15"));
    assert!(opaque.contains("literal.key"));
    Ok(())
}
#[test]
fn linked_native_records_refuse_missing_sources_conflicts_and_invalid_ownership()
-> Result<(), Error> {
    let plan = plan()?;
    let source = fixture("source")?;
    let context = fixture("context")?;
    let expected = fixture("expected")?;
    for pointer in [
        "/email/data_classification/policy",
        "/email/data_classification/policy/group",
        "/email/data_classification/discovery_details/0/rule",
    ] {
        let mut src = source.clone();
        let (parent, key) = pointer
            .rsplit_once('/')
            .ok_or_else(|| Error::Invalid("fixture pointer".into()))?;
        remove(
            src.pointer_mut(parent)
                .ok_or_else(|| Error::Invalid("fixture parent".into()))?,
            key,
        )?;
        assert!(
            project(&plan, &src, &expected)?.0.is_none(),
            "source-less target {pointer}"
        );
    }
    for (pointer, value) in [
        ("/email/data_classification/policy", Value::Null),
        (
            "/email/data_classification/policy/uid_numeric",
            json!(9223372036854775808u64),
        ),
        (
            "/email/data_classification/policy/is_applied",
            json!("false"),
        ),
        (
            "/email/data_classification/policy/group/privileges",
            json!(["read", null]),
        ),
        (
            "/email/data_classification/policy/data",
            json!("x".repeat(65537)),
        ),
        (
            "/email/data_classification/discovery_details/0/rule/uid_numeric",
            json!(0.5),
        ),
    ] {
        let mut src = source.clone();
        *src.pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid(pointer.into()))? = value;
        assert!(project(&plan, &src, &context)?.0.is_none(), "{pointer}");
    }
    let mut src = source.clone();
    remove(&mut src["email"]["data_classification"]["policy"], "uid")?;
    assert!(project(&plan, &src, &context)?.0.is_none());
    let mut src = source.clone();
    remove(
        &mut src["email"]["data_classification"]["discovery_details"][0]["rule"],
        "uid",
    )?;
    assert!(project(&plan, &src, &context)?.0.is_none());
    let mut src = source.clone();
    src["email"]["data_classification"]["discovery_details"] =
        json!(vec![source["email"]["data_classification"]["discovery_details"][0].clone(); 4096]);
    assert!(
        project(&plan, &src, &context)?.0.is_none(),
        "aggregate constructed-record limit must include linked objects"
    );
    for (pointer, value) in [
        ("/entity/target/0/id", json!("conflict")),
        ("/group/0/ecspect/context/role", json!("process_group")),
        (
            "/ecspect/target/email_classification_policy_link/0/policy_ref",
            json!("/entity/target/99"),
        ),
        (
            "/ecspect/target/classification_policy_group_link/0/group_ref",
            json!("/group/99"),
        ),
        (
            "/ecspect/target/email_discovery_rule_link/0/rule_ref",
            json!("/rule/99"),
        ),
    ] {
        let mut ctx = expected.clone();
        *ctx.pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid(pointer.into()))? = value;
        assert!(project(&plan, &source, &ctx)?.0.is_none(), "{pointer}");
    }
    let mut ctx = expected.clone();
    ctx["ecspect"]["target"]["email_classification_policy_link"] = json!([
        expected["ecspect"]["target"]["email_classification_policy_link"][0],
        expected["ecspect"]["target"]["email_classification_policy_link"][0]
    ]);
    assert!(project(&plan, &source, &ctx)?.0.is_none());
    // A dangling source owner cannot be legitimized by newly constructing it.
    let mut ctx = context.clone();
    ctx["entity"] = expected["entity"].clone();
    ctx["ecspect"]["target"]["email_classification_policy_link"] =
        expected["ecspect"]["target"]["email_classification_policy_link"].clone();
    assert!(project(&plan, &source, &ctx)?.0.is_none());
    let mut ctx = context.clone();
    ctx["entity"] = json!({"target":expected["entity"]["target"][0]});
    assert!(project(&plan, &source, &ctx)?.0.is_none());
    Ok(())
}

#[test]
fn expected_linked_fixture_satisfies_current_native_catalogue() -> Result<(), Error> {
    use ecspect_core::validation::{Selection, ValidationPlan};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::Event {
            definition: "events/messaging/email".into(),
            activity: "send".into(),
            profiles: vec!["profiles/messaging/email_source_context".into()],
        },
    )?;
    let expected = fixture("expected")?;
    let raw = serde_json::to_vec(&expected)?;
    let report = plan.validate_raw(&raw)?;
    assert!(
        report.structure_valid(),
        "{}",
        serde_json::to_string(&report)?
    );
    for (pointer, value) in [
        (
            "/entity/target/0/raw/uid_numeric",
            json!("9007199254740993"),
        ),
        ("/group/0/id/2", json!("9223372036854775808")),
        ("/group/0/ecspect/group/privileges", json!([1])),
        ("/rule/0/id/1", json!(9223372036854775807i64)),
    ] {
        let mut bad = expected.clone();
        *bad.pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid(pointer.into()))? = value;
        assert!(
            !plan
                .validate_raw(&serde_json::to_vec(&bad)?)?
                .structure_valid(),
            "{pointer}"
        );
    }
    Ok(())
}

#[test]
fn linked_declaration_refuses_an_undeclared_native_target() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut declaration = declaration()?;
    declaration["anchored_record_groups"][0]["linked_records"][0]["fields"][0]["target"] =
        json!("accidental_unknown_name");
    let expression = format!(
        "std.deserialize 'Json {}",
        serde_json::to_string(&serde_json::to_string(&declaration)?)?
    );
    assert!(
        ConversionPlan::compile(&Catalogue::load(&root)?, expression.as_bytes()).is_err(),
        "an unknown event field passing open JSON validation is not native projection authority"
    );
    Ok(())
}
