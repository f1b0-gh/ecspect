//! Counts preserve source facts; they never establish aggregation completeness.
use super::*;
use ecspect_core::raw_document::RawDocument;

fn candidate<'a>(
    result: &'a ecspect_core::conversion::Projection<'_, '_>,
) -> Result<&'a str, Error> {
    result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid(format!("count candidate refused: {:?}", result.report)))
}

pub(super) fn exercise(
    plan: &ConversionPlan,
    uid: u64,
    activity: u64,
    base: &Value,
) -> Result<Value, Error> {
    let context = serde_json::to_vec(base)?;
    let mut witnesses = Vec::new();
    let mut accepted = 0;
    let mut refused = 0;
    for (token, value) in [
        (None, None),
        (Some("0"), Some(0_i64)),
        (Some("1"), Some(1)),
        (Some("9007199254740993"), Some(9007199254740993)),
        (Some("9223372036854775807"), Some(i64::MAX)),
        (Some("1e3"), Some(1000)),
    ] {
        let suffix = token.map(|v| format!(",\"count\":{v}")).unwrap_or_default();
        let source = format!(r#"{{"class_uid":{uid},"activity_id":{activity}{suffix}}}"#);
        let mut expected = base.clone();
        if let Some(value) = value {
            // serde_json distinguishes an exponent spelling (float variant) from
            // its integer value. Keep this small exact fixture explicit; the
            // raw token and exact integer are checked independently below.
            expected["event"]["ecspect"]["aggregation"]["count"] = if token == Some("1e3") {
                json!(1000.0)
            } else {
                json!(value)
            };
        }
        let result = plan.project(source.as_bytes(), &context)?;
        let output = candidate(&result)?;
        assert_eq!(serde_json::from_str::<Value>(output)?, expected);
        let parsed = RawDocument::parse(output.as_bytes())?;
        let actual = parsed
            .root()
            .get("event")
            .and_then(|v| v.get("ecspect"))
            .and_then(|v| v.get("aggregation"))
            .and_then(|v| v.get("count"));
        assert_eq!(actual.and_then(|v| v.number_token()), token);
        assert_eq!(
            actual.and_then(|v| v.number()).and_then(|v| v.as_i64()),
            value
        );
        assert_eq!(result.original, source.as_bytes());
        assert_eq!(result.context, context);
        assert!(!result.report.complete_source_conversion);
        assert!(result.report.refusal.is_none());
        witnesses.push(json!({"source_json":source,"context":base,"expected":expected,"candidate":output,"candidate_sha256":result.report.candidate_sha256}));
        accepted += 1;
    }
    // The count alone supplies no event.start/end. Unconverted source windows
    // remain visible; this projection does not decide their class-specific meaning.
    let source = format!(
        r#"{{"class_uid":{uid},"activity_id":{activity},"count":1e3,"start_time":10,"end_time":20}}"#
    );
    let mut existing = base.clone();
    existing["event"]["ecspect"]["aggregation"]["count"] = json!(1000);
    let ctx = serde_json::to_vec(&existing)?;
    let result = plan.project(source.as_bytes(), &ctx)?;
    assert_eq!(
        serde_json::from_str::<Value>(candidate(&result)?)?,
        existing
    );
    assert_eq!(
        serde_json::to_value(result.report.rules[0].effect)?,
        "already_present"
    );
    assert_eq!(
        result.report.unconverted_source_attributes,
        ["end_time", "start_time"]
    );
    witnesses.push(json!({"source_json":source,"context":existing,"expected":existing,"candidate":candidate(&result)?,"candidate_sha256":result.report.candidate_sha256}));
    accepted += 1;
    for token in [
        "null",
        "true",
        "\"1\"",
        "[]",
        "{}",
        "-1",
        "0.5",
        "1.00000000000000001",
        "9223372036854775808",
        "9223372036854775807.0000000000000001",
        "18446744073709551615",
        "1e400",
    ] {
        let source = format!(r#"{{"class_uid":{uid},"activity_id":{activity},"count":{token}}}"#);
        let result = plan.project(source.as_bytes(), &context)?;
        assert!(result.candidate.is_none(), "{token}");
        assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
        assert_eq!(result.original, source.as_bytes());
        assert_eq!(result.context, context);
        refused += 1;
    }
    for value in [json!(1001), json!([1000]), json!(null)] {
        let mut wrong = base.clone();
        wrong["event"]["ecspect"]["aggregation"]["count"] = value;
        let bytes = serde_json::to_vec(&wrong)?;
        let result = plan.project(source.as_bytes(), &bytes)?;
        assert!(result.candidate.is_none());
        assert_eq!(
            serde_json::to_value(result.report.refusal)?,
            "target_conflict"
        );
        assert_eq!(result.context, bytes);
        refused += 1;
    }
    let absent = format!(r#"{{"class_uid":{uid},"activity_id":{activity}}}"#);
    let result = plan.project(absent.as_bytes(), &ctx)?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        "target_without_source"
    );
    refused += 1;
    for (class, action) in [(uid + 1, activity), (uid, 65535)] {
        let source = format!(r#"{{"class_uid":{class},"activity_id":{action},"count":1}}"#);
        let result = plan.project(source.as_bytes(), &context)?;
        assert!(result.candidate.is_none());
        assert_eq!(
            serde_json::to_value(result.report.refusal)?,
            "source_header"
        );
        refused += 1;
    }
    assert_eq!((accepted, refused), (7, 18));
    Ok(json!({"activity":activity,"accepted":accepted,"refused":refused,"witnesses":witnesses}))
}

#[test]
#[ignore = "maintained count campaign; explicit root and independent witnesses"]
fn maintained_authentication_count_preserves_expected_contexts() -> Result<(), Error> {
    let root = PathBuf::from(
        env::var_os("ECSPECT_COUNT_ROOT")
            .ok_or_else(|| Error::Invalid("explicit count catalogue root required".into()))?,
    )
    .canonicalize()?;
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, "ocsf.authentication.count")?;
    assert_eq!(plan.identity().source.class_uid, 3002);
    assert_eq!(plan.identity().source.class, "authentication");
    assert_eq!(
        plan.routes()
            .iter()
            .flat_map(|r| r.source_activities.iter().copied())
            .collect::<std::collections::BTreeSet<_>>(),
        [0, 1, 2, 3, 4, 5, 6, 7, 99].into_iter().collect()
    );
    let mut routes = Vec::new();
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let mut base = context(activity);
        base["@timestamp"] = json!("2026-11-21T12:00:00Z");
        base["event"] =
            json!({"kind":"event","dataset":"qualification.count","category":["authentication"]});
        if activity == 2 {
            base["user"] = json!({"target":{"name":"independent-session-subject"}});
        }
        if matches!(activity, 0 | 99) {
            base["ecspect"]["normalization"]["unmapped"] = json!([{"source_field":"activity_id","reason":if activity==0 {"unknown_value"} else {"unsupported"}}]);
        }
        let mut report = exercise(&plan, 3002, activity, &base)?;
        let mut wrong = base;
        wrong["ecspect"]["activity"] = json!("__invalid_activity");
        let source = format!(r#"{{"class_uid":3002,"activity_id":{activity},"count":1}}"#);
        let bytes = serde_json::to_vec(&wrong)?;
        let result = plan.project(source.as_bytes(), &bytes)?;
        assert!(result.candidate.is_none());
        assert_eq!(
            serde_json::to_value(result.report.refusal)?,
            "target_invalid"
        );
        assert_eq!(result.context, bytes);
        report["context_refused"] = json!(1);
        routes.push(report);
    }
    let output = env::var_os("ECSPECT_COUNT_WITNESS")
        .ok_or_else(|| Error::Invalid("count witness output required".into()))?;
    fs::write(
        output,
        serde_json::to_vec_pretty(
            &json!({"catalogue_root":root,"group":"authentication","identity":plan.identity(),"routes":routes,"complete_source_conversion":false,"full_count_family_qualified":false}),
        )?,
    )?;
    Ok(())
}

pub(super) fn root() -> Result<PathBuf, Error> {
    let root = env::var_os("ECSPECT_COUNT_ROOT")
        .ok_or_else(|| Error::Invalid("explicit count catalogue root required".into()))?;
    Ok(PathBuf::from(root).canonicalize()?)
}

type Context = fn(&str, u64, &str, &str) -> Value;
type NegativeContexts = fn(&str, u64, &str, &Value) -> Result<Vec<(Value, &'static str)>, Error>;

pub(super) fn refuse_context(
    plan: &ConversionPlan,
    uid: u64,
    activity: u64,
    context: &Value,
    reason: &str,
) -> Result<(), Error> {
    let raw = format!(r#"{{"class_uid":{uid},"activity_id":{activity},"count":1}}"#);
    let bytes = serde_json::to_vec(context)?;
    let result = plan.project(raw.as_bytes(), &bytes)?;
    assert!(result.candidate.is_none());
    assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
    assert_eq!(result.original, raw.as_bytes());
    assert_eq!(result.context, bytes);
    Ok(())
}

pub(super) fn write_campaign(
    root: &std::path::Path,
    group: &str,
    families: Vec<Value>,
) -> Result<(), Error> {
    let output = env::var_os("ECSPECT_COUNT_WITNESS")
        .ok_or_else(|| Error::Invalid("count witness path required".into()))?;
    fs::write(
        output,
        serde_json::to_vec_pretty(&json!({"catalogue_root":root,"group":group,
        "families":families,"complete_campaign":true,"complete_source_conversion":false}))?,
    )?;
    Ok(())
}

pub(super) fn run_events(
    group: &str,
    cases: &[(&str, u64, &str)],
    context: Context,
    negatives: NegativeContexts,
    expected_extra: fn(&str) -> usize,
) -> Result<(), Error> {
    let root = root()?;
    let catalogue = Catalogue::load(&root)?;
    let filter = env::var("ECSPECT_COUNT_CLASS").ok();
    assert!(
        filter
            .as_ref()
            .is_none_or(|s| cases.iter().any(|(name, _, _)| name == s))
    );
    let mut families = Vec::new();
    for &(name, uid, text) in cases {
        if filter.as_ref().is_some_and(|f| f != name) {
            continue;
        }
        let mut routes = Vec::new();
        for item in text.split(',') {
            let (id, target) = item
                .split_once(':')
                .ok_or_else(|| Error::Invalid("fixture activity".into()))?;
            let (class, action) = target
                .split_once('/')
                .ok_or_else(|| Error::Invalid("fixture classification".into()))?;
            routes.push((
                id.parse::<u64>()
                    .map_err(|_| Error::Invalid("fixture code".into()))?,
                class,
                action,
            ));
        }
        routes.extend([(0, "", ""), (99, "", "")]);
        let plan = ConversionPlan::load(&catalogue, &format!("ocsf.{name}.count"))?;
        assert_eq!(plan.identity().source.class_uid, uid);
        assert_eq!(plan.identity().source.class, name);
        assert_eq!(
            plan.routes()
                .iter()
                .flat_map(|r| r.source_activities.iter().copied())
                .collect::<std::collections::BTreeSet<_>>(),
            routes.iter().map(|(id, _, _)| *id).collect()
        );
        let mut reports = Vec::new();
        let mut extra = 0;
        for (activity, class, action) in routes {
            let base = context(name, activity, class, action);
            let mut report = exercise(&plan, uid, activity, &base)?;
            let mut wrong = base.clone();
            wrong["ecspect"]["activity"] = json!("__invalid_activity");
            refuse_context(&plan, uid, activity, &wrong, "target_invalid")?;
            let cases = negatives(name, activity, class, &base)?;
            for (ctx, reason) in &cases {
                refuse_context(&plan, uid, activity, ctx, reason)?;
            }
            extra += cases.len();
            report["context_refused"] = json!(1 + cases.len());
            reports.push(report);
        }
        assert_eq!(extra, expected_extra(name), "{name}");
        families.push(json!({"identity":plan.identity(),"routes":reports}));
    }
    assert!(!families.is_empty());
    write_campaign(&root, group, families)
}

#[test]
#[ignore = "maintained count base and inventory routes with independent context"]
fn maintained_base_inventory_count_preserves_independent_context() -> Result<(), Error> {
    let root = root()?;
    let catalogue = Catalogue::load(&root)?;
    let mut families = Vec::new();
    for (name, uid, activities) in [
        ("base_event", 0, vec![0, 99]),
        ("inventory_info", 5001, vec![0, 1, 2, 99]),
    ] {
        let plan = ConversionPlan::load(&catalogue, &format!("ocsf.{name}.count"))?;
        assert_eq!(plan.identity().source.class_uid, uid);
        assert_eq!(
            plan.routes()
                .iter()
                .flat_map(|r| r.source_activities.iter().copied())
                .collect::<std::collections::BTreeSet<_>>(),
            activities.iter().copied().collect()
        );
        let mut reports = Vec::new();
        for activity in activities {
            let classified = !matches!(activity, 0 | 99);
            let mut base = json!({"@timestamp":"2026-11-20T12:00:00Z","event":{"kind":"event","dataset":"qualification.count"}});
            if classified {
                base["host"] = json!({"name":"independent-inventory-host"});
                base["event"]["kind"] = json!("asset");
                base["event"]["action"] = json!(if activity == 1 { "log" } else { "collect" });
            } else {
                base["ecspect"]["normalization"]["unmapped"] = json!([{"source_field":"activity_id","reason":if activity==0 {"unknown_value"} else {"unsupported"}}]);
            }
            let mut report = exercise(&plan, uid, activity, &base)?;
            let mut wrong = base.clone();
            wrong["event"]["kind"] = json!("__invalid_ecs_kind");
            refuse_context(&plan, uid, activity, &wrong, "target_invalid")?;
            let mut negatives = 1;
            if classified {
                let mut missing = base.clone();
                missing
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("fixture object".into()))?
                    .remove("host");
                refuse_context(&plan, uid, activity, &missing, "target_invalid")?;
                negatives += 1;
                wrong = base.clone();
                wrong["event"]["action"] = json!(if activity == 1 { "collect" } else { "log" });
                refuse_context(&plan, uid, activity, &wrong, "context_action")?;
                negatives += 1;
            }
            report["context_refused"] = json!(negatives);
            reports.push(report);
        }
        families.push(json!({"identity":plan.identity(),"routes":reports}));
    }
    write_campaign(&root, "base_inventory", families)
}
