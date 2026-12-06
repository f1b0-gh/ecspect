use super::*;
use ecspect_core::raw_document::RawDocument;

const TARGET: &str = "event.ecspect.original.size";

#[test]
fn optional_header_uids_must_agree_with_pinned_class_and_activity() -> Result<(), Error> {
    for (class, uid, activity, type_uid, category_uid, bytes) in [
        (
            "authentication",
            3002_u64,
            1_u64,
            300201_u64,
            3_u64,
            serde_json::to_vec(&context(1))?,
        ),
        ("base_event", 0, 99, 99, 0, b"{}".to_vec()),
        (
            "win/registry_value_query",
            205005,
            1,
            20500501,
            5,
            br#"{"host":{"name":"independent"},"event":{"kind":"asset","action":"query"}}"#
                .to_vec(),
        ),
    ] {
        let (fixture, spec) = if class == "authentication" {
            fixture()?
        } else {
            state_fixture(class, uid, if uid == 0 { &[] } else { &[1] })?
        };
        let plan = fixture.compile(&spec)?;
        let absent = format!(r#"{{"class_uid":{uid},"activity_id":{activity},"raw_data_size":7}}"#);
        assert!(plan.project(absent.as_bytes(), &bytes)?.candidate.is_some());
        for (field, expected) in [("type_uid", type_uid), ("category_uid", category_uid)] {
            for token in [
                expected.to_string(),
                format!("{expected}.000"),
                format!("{expected}e0"),
            ] {
                let raw = format!(
                    r#"{{"class_uid":{uid},"activity_id":{activity},"{field}":{token},"raw_data_size":7}}"#
                );
                let projected = plan.project(raw.as_bytes(), &bytes)?;
                assert!(
                    projected.candidate.is_some(),
                    "{class}: {:?}",
                    projected.report
                );
            }
            for token in [
                (expected + 1).to_string(),
                "null".into(),
                "true".into(),
                format!("\"{expected}\""),
                "[]".into(),
                "{}".into(),
                "-1".into(),
                format!("{expected}.000000000000001"),
                "18446744073709551616".into(),
                "1e400".into(),
            ] {
                let raw = format!(
                    r#"{{"class_uid":{uid},"activity_id":{activity},"{field}":{token},"raw_data_size":7}}"#
                );
                let projected = plan.project(raw.as_bytes(), &bytes)?;
                assert!(
                    projected.candidate.is_none(),
                    "{class} accepted {field}={token}"
                );
                assert_eq!(
                    serde_json::to_value(projected.report.refusal)?,
                    "source_header"
                );
                assert!(projected.report.route.is_none());
                assert_eq!(projected.original, raw.as_bytes());
                assert_eq!(projected.context, bytes);
            }
        }
    }
    Ok(())
}

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    let fields = json!({TARGET:{"cardinality":"scalar","minimum":0}});
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"original_event","instantiated_as":"original","roles":["target"],
            "fields":[{"path":TARGET,"type":"long"}]
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"original_event","classes":["authentication","session"],
            "requirements":{"format_version":1,"domain":"identity"},
            "schema":{"format_version":1,"fields":fields}
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({
            "record":"unclassified","schema":{"format_version":1,"fields":fields}
        }))?,
    )?;
    spec["id"] = json!("ocsf.authentication.original_size");
    spec["rules"] = json!([{"operation":"identity_byte_count","source_field":"raw_data_size",
        "target_path":TARGET,"target_object":"objects/flags",
        "meaning":"Source-reported original event size in bytes, never recomputed from normalized JSON or inferred encoding"}]);
    Ok((f, spec))
}

#[test]
fn byte_count_preserves_exact_tokens_and_independent_context_for_all_source_activities()
-> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        for token in [
            "0",
            "-0",
            "1",
            "1e3",
            "1000.000",
            "9007199254740993",
            "9223372036854775807",
        ] {
            let raw = format!(
                r#"{{"class_uid":3002,"activity_id":{activity},"raw_data_size":{token},"raw_data":"é"}}"#
            );
            let ctx = serde_json::to_vec(&context(activity))?;
            let result = plan.project(raw.as_bytes(), &ctx)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
            let document = RawDocument::parse(candidate.as_bytes())?;
            let value = document
                .root()
                .get("event")
                .and_then(|v| v.get("ecspect"))
                .and_then(|v| v.get("original"))
                .and_then(|v| v.get("size"));
            assert_eq!(value.and_then(|v| v.number_token()), Some(token));
            let mut expected = context(activity);
            expected["event"]["ecspect"]["original"]["size"] = serde_json::from_str(token)?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(result.original, raw.as_bytes());
            assert_eq!(result.context, ctx);
            assert_eq!(serde_json::to_value(result.report.rules[0].effect)?, "copy");
            assert_eq!(result.report.unconverted_source_attributes, ["raw_data"]);
            assert!(!result.report.complete_source_conversion);
        }
    }
    Ok(())
}

#[test]
fn byte_count_absence_is_not_zero_and_invalid_values_refuse_atomically() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(1))?;
    let result = plan.project(br#"{"class_uid":3002,"activity_id":1}"#, &ctx)?;
    assert_eq!(
        serde_json::from_str::<Value>(
            result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid("missing candidate".into()))?
        )?,
        context(1)
    );
    assert_eq!(
        serde_json::to_value(result.report.rules[0].effect)?,
        "absent"
    );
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
        let raw = format!(r#"{{"class_uid":3002,"activity_id":1,"raw_data_size":{token}}}"#);
        let result = plan.project(raw.as_bytes(), &ctx)?;
        assert!(result.candidate.is_none(), "{token}");
        assert_eq!(
            serde_json::to_value(result.report.refusal)?,
            "source_value",
            "{token}"
        );
        assert_eq!(result.report.refused_rule, Some(0));
    }
    // No raw_data required; its encoding/length is not an oracle for this fact.
    let result = plan.project(
        br#"{"class_uid":3002,"activity_id":1,"raw_data_size":17}"#,
        &ctx,
    )?;
    assert!(result.candidate.is_some());
    Ok(())
}

#[test]
fn byte_count_conflicts_and_missing_source_preserve_context() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let mut expected = context(1);
    expected["event"]["ecspect"]["original"]["size"] = json!(1000);
    let ctx = serde_json::to_vec(&expected)?;
    let raw = br#"{"class_uid":3002,"activity_id":1,"raw_data_size":1e3}"#;
    let result = plan.project(raw, &ctx)?;
    assert_eq!(
        serde_json::from_str::<Value>(
            result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid("missing candidate".into()))?
        )?,
        expected
    );
    assert_eq!(
        serde_json::to_value(result.report.rules[0].effect)?,
        "already_present"
    );
    for (raw, reason) in [
        (
            br#"{"class_uid":3002,"activity_id":1,"raw_data_size":1001}"#.as_slice(),
            "target_conflict",
        ),
        (
            br#"{"class_uid":3002,"activity_id":1}"#.as_slice(),
            "target_without_source",
        ),
    ] {
        let result = plan.project(raw, &ctx)?;
        assert!(result.candidate.is_none());
        assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
        assert_eq!(result.context, ctx);
    }
    let result = plan.project(raw, b"{}")?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        "target_invalid"
    );
    Ok(())
}

#[test]
fn byte_count_admission_requires_source_long_and_current_native_long_owner() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    f.compile(&spec)?;
    for field in ["is_mfa", "status_id", "raw_data", "no_such_field"] {
        spec["rules"][0]["source_field"] = json!(field);
        assert!(f.compile(&spec).is_err(), "{field}");
    }
    spec["rules"][0]["source_field"] = json!("raw_data_size");
    for kind in ["double", "keyword", "boolean"] {
        fs::write(
            f.0.join("catalogue/object.ncl"),
            nickel(
                &json!({"name":"original_event","instantiated_as":"original","roles":["target"],"fields":[{"path":TARGET,"type":kind}]}),
            )?,
        )?;
        assert!(f.compile(&spec).is_err(), "{kind}");
    }
    Ok(())
}

#[test]
#[ignore = "explicit maintained original-size campaign; writes compact witnesses"]
fn maintained_original_size_routes_preserve_expected_candidates() -> Result<(), Error> {
    let root = super::maintained_size_root()?;
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.authentication.original_size",
    )?;
    let mut witnesses = Vec::new();
    let mut accepted = 0;
    let mut refused = 0;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let mut base = context(activity);
        base["@timestamp"] = json!("2026-11-20T12:00:00Z");
        base["event"] = json!({"kind":"event","dataset":"qualification.original_size","category":["authentication"]});
        if activity == 2 {
            base["user"] = json!({"target":{"name":"independently-qualified-session-subject"}});
        }
        if matches!(activity, 0 | 99) {
            base["ecspect"]["normalization"]["unmapped"] = json!([{
                "source_field":"activity_id", "reason":if activity == 0 {"unknown_value"} else {"unsupported"}
            }]);
        }
        let ctx = serde_json::to_vec(&base)?;
        for size in [
            None,
            Some(0_i64),
            Some(1),
            Some(9007199254740993),
            Some(i64::MAX),
        ] {
            let mut input = json!({"class_uid":3002,"activity_id":activity});
            let mut expected = base.clone();
            if let Some(size) = size {
                input["raw_data_size"] = json!(size);
                expected["event"]["ecspect"]["original"]["size"] = json!(size);
            }
            let raw = serde_json::to_vec(&input)?;
            let result = plan.project(&raw, &ctx)?;
            let candidate = result.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!("activity {activity}: {:?}", result.report))
            })?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert!(!result.report.complete_source_conversion);
            assert!(result.report.refusal.is_none());
            accepted += 1;
            if size.is_none() || size == Some(i64::MAX) {
                witnesses.push(json!({"source":input,"context":base,"expected":expected,"candidate":candidate,"candidate_sha256":result.report.candidate_sha256,"effects":result.report.rules}));
            }
        }
        for token in [
            "null",
            "\"1\"",
            "-1",
            "0.5",
            "[]",
            "true",
            "9223372036854775808",
        ] {
            let raw =
                format!(r#"{{"class_uid":3002,"activity_id":{activity},"raw_data_size":{token}}}"#);
            let result = plan.project(raw.as_bytes(), &ctx)?;
            assert!(result.candidate.is_none());
            assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
            refused += 1;
        }
    }
    assert_eq!(accepted, 45);
    assert_eq!(refused, 63);
    let output = env::var_os("ECSPECT_CONVERSION_WITNESS")
        .ok_or_else(|| Error::Invalid("witness output required".into()))?;
    fs::write(
        output,
        serde_json::to_vec(
            &json!({"identity":plan.identity(),"catalogue_root":root,"accepted":accepted,"refused":refused,"witnesses":witnesses}),
        )?,
    )?;
    Ok(())
}

pub(super) fn state_fixture(
    class: &str,
    uid: u64,
    activities: &[u64],
) -> Result<(Fixture, Value), Error> {
    let (f, mut spec) = fixture()?;
    let path = f.0.join("catalogue/manifest.ncl");
    let mut manifest = ecspect_core::evaluate(&path, None)?;
    manifest["entries"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture entries".into()))?
        .push(json!({"id":"states/observed","kind":"state","module":"state.ncl"}));
    fs::write(&path, nickel(&manifest)?)?;
    fs::write(
        f.0.join("catalogue/state.ncl"),
        nickel(&json!({
            "name":"observed","event_kind":"asset",
            "requirements":{"format_version":1,"domain":"endpoint"},
            "schema":{"format_version":1,"fields":{
                TARGET:{"cardinality":"scalar","minimum":0},
                "host.name":{"cardinality":"scalar","required":true},
                "event.action":{"cardinality":"scalar","allowed_values":["log","collect","query"]}
            }}
        }))?,
    )?;
    spec["source"]["class"] = json!(class);
    spec["source"]["class_uid"] = json!(uid);
    let mut routes: Vec<_> = activities
        .iter()
        .map(|id| {
            let action = if class == "inventory_info" {
                if *id == 1 { "log" } else { "collect" }
            } else {
                "query"
            };
            json!({"source_activities":[id],"context_action":action,
            "target":{"kind":"state","definition":"states/observed"}})
        })
        .collect();
    routes.push(
        json!({"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}),
    );
    spec["routes"] = json!(routes);
    Ok((f, spec))
}

#[test]
fn byte_count_state_routes_require_independent_validated_state_context() -> Result<(), Error> {
    let (f, mut spec) = state_fixture("inventory_info", 5001, &[1, 2])?;
    let plan = f.compile(&spec)?;
    for activity in [1, 2] {
        let source = format!(
            r#"{{"class_uid":5001,"activity_id":{activity},"raw_data_size":9007199254740993}}"#
        );
        let action = if activity == 1 { "log" } else { "collect" };
        let base =
            json!({"host":{"name":"independent-host"},"event":{"kind":"asset","action":action}});
        let ctx = serde_json::to_vec(&base)?;
        let result = plan.project(source.as_bytes(), &ctx)?;
        let mut expected = base;
        expected["event"]["ecspect"]["original"]["size"] = json!(9007199254740993_u64);
        assert_eq!(
            serde_json::from_str::<Value>(
                result
                    .candidate
                    .as_deref()
                    .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?
            )?,
            expected
        );
        assert!(!result.report.complete_source_conversion);
        for bad in [
            json!({"host":{"name":"x"},"event":{"kind":"event","action":action}}),
            json!({"event":{"kind":"asset","action":action}}),
            json!({"host":{"name":"x"},"event":{"kind":"asset","action":action},"ecspect":{"class":"authentication"}}),
        ] {
            let ctx = serde_json::to_vec(&bad)?;
            let result = plan.project(source.as_bytes(), &ctx)?;
            assert!(result.candidate.is_none(), "{bad}");
            assert_eq!(
                serde_json::to_value(result.report.refusal)?,
                "target_invalid"
            );
        }
    }
    // Special activities cannot silently become an inventory observation.
    spec["routes"][2]["target"] = json!({"kind":"state","definition":"states/observed"});
    spec["routes"][2]["context_action"] = json!("log");
    assert!(f.compile(&spec).is_err());
    spec["routes"][2]["target"] =
        json!({"kind":"event","definition":"events/auth","activity":"logon","profiles":[]});
    spec["routes"][2]["context_action"] = Value::Null;
    assert!(f.compile(&spec).is_err());
    Ok(())
}

#[test]
fn byte_count_namespaced_source_is_an_exact_pinned_key_not_a_path() -> Result<(), Error> {
    let (f, mut spec) = state_fixture("win/registry_value_query", 205005, &[1])?;
    let plan = f.compile(&spec)?;
    let result = plan.project(
        br#"{"class_uid":205005,"activity_id":1,"raw_data_size":7}"#,
        br#"{"host":{"name":"independent-host"},"event":{"kind":"asset","action":"query"}}"#,
    )?;
    assert!(result.candidate.is_some(), "{:?}", result.report);
    for name in [
        "/win/registry_value_query",
        "win//registry_value_query",
        "win/../registry_value_query",
        "win/registry_value_query/",
        "win/registry_value_query.ncl",
        "WIN/registry_value_query",
        "no_such_namespace/registry_value_query",
    ] {
        spec["source"]["class"] = json!(name);
        assert!(f.compile(&spec).is_err(), "{name}");
    }
    spec["source"]["class"] = json!("win/registry_value_query");
    spec["source"]["class_uid"] = json!(5001);
    assert!(f.compile(&spec).is_err());
    Ok(())
}

#[test]
fn byte_count_state_route_does_not_accept_another_source_activity_action() -> Result<(), Error> {
    let (f, spec) = state_fixture("inventory_info", 5001, &[1, 2])?;
    let plan = f.compile(&spec)?;
    // OCSF activity 1 is Log, not Collect. The shared inventory shape alone
    // cannot establish this correspondence; independent context must agree.
    let source = br#"{"class_uid":5001,"activity_id":1,"raw_data_size":7}"#;
    let ctx = br#"{"host":{"name":"x"},"event":{"kind":"asset","action":"collect"}}"#;
    let result = plan.project(source, ctx)?;
    assert!(
        result.candidate.is_none(),
        "log source admitted with collect context"
    );
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        "context_action"
    );
    Ok(())
}

#[test]
#[ignore = "explicit maintained original-size base/state campaign; compact witnesses"]
fn maintained_original_size_base_and_inventory_preserve_independent_context() -> Result<(), Error> {
    let root = super::maintained_size_root()?;
    let catalogue = Catalogue::load(&root)?;
    let mut witnesses = Vec::new();
    let mut accepted = 0;
    let mut source_refused = 0;
    let mut context_refused = 0;
    for (id, uid, activities) in [
        ("ocsf.base_event.original_size", 0, vec![0, 99]),
        ("ocsf.inventory_info.original_size", 5001, vec![0, 1, 2, 99]),
    ] {
        let plan = ConversionPlan::load(&catalogue, id)?;
        for activity in activities {
            let classified = !matches!(activity, 0 | 99);
            let mut base = json!({"@timestamp":"2026-11-20T12:00:00Z",
                "event":{"kind":"event","dataset":"qualification.original_size"}});
            if classified {
                base["host"] = json!({"name":"independent-inventory-host"});
                base["event"]["kind"] = json!("asset");
                base["event"]["action"] = json!(if activity == 1 { "log" } else { "collect" });
            } else {
                base["ecspect"]["normalization"]["unmapped"] = json!([{
                    "source_field":"activity_id", "reason":if activity == 0 {"unknown_value"} else {"unsupported"}
                }]);
            }
            let ctx = serde_json::to_vec(&base)?;
            for size in [None, Some(0_i64), Some(9223372036854775807)] {
                let mut source = json!({"class_uid":uid,"activity_id":activity});
                let mut expected = base.clone();
                if let Some(size) = size {
                    source["raw_data_size"] = json!(size);
                    expected["event"]["ecspect"]["original"]["size"] = json!(size);
                }
                let bytes = serde_json::to_vec(&source)?;
                let result = plan.project(&bytes, &ctx)?;
                let candidate = result.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!("{id}/{activity}: {:?}", result.report))
                })?;
                assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
                assert!(!result.report.complete_source_conversion);
                assert!(
                    result
                        .report
                        .target_validation
                        .as_ref()
                        .is_some_and(|v| v.structure_valid())
                );
                witnesses.push(json!({"id":id,"activity":activity,"source":source,"context":base,
                    "expected":expected,"candidate":candidate,"candidate_sha256":result.report.candidate_sha256,
                    "rule_effects":result.report.rules,"identity":plan.identity()}));
                accepted += 1;
            }
            for value in [
                json!(null),
                json!(-1),
                json!("7"),
                json!(9223372036854775808_u64),
            ] {
                let source = serde_json::to_vec(
                    &json!({"class_uid":uid,"activity_id":activity,"raw_data_size":value}),
                )?;
                let result = plan.project(&source, &ctx)?;
                assert!(result.candidate.is_none());
                assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
                source_refused += 1;
            }
            if classified {
                let source = serde_json::to_vec(
                    &json!({"class_uid":uid,"activity_id":activity,"raw_data_size":7}),
                )?;
                for action in [
                    json!(null),
                    json!("unknown"),
                    json!(["log", "collect"]),
                    json!(if activity == 1 { "collect" } else { "log" }),
                ] {
                    let mut bad = base.clone();
                    bad["event"]["action"] = action;
                    let ctx = serde_json::to_vec(&bad)?;
                    let result = plan.project(&source, &ctx)?;
                    assert!(result.candidate.is_none());
                    assert_eq!(
                        serde_json::to_value(result.report.refusal)?,
                        "context_action"
                    );
                    context_refused += 1;
                }
                let mut bad = base.clone();
                bad.as_object_mut()
                    .ok_or_else(|| Error::Invalid("fixture object".into()))?
                    .remove("host");
                let ctx = serde_json::to_vec(&bad)?;
                let result = plan.project(&source, &ctx)?;
                assert!(result.candidate.is_none());
                assert_eq!(
                    serde_json::to_value(result.report.refusal)?,
                    "target_invalid"
                );
                context_refused += 1;
            }
        }
    }
    assert_eq!((accepted, source_refused, context_refused), (18, 24, 10));
    let output = env::var_os("ECSPECT_STATE_SIZE_WITNESS")
        .ok_or_else(|| Error::Invalid("state size witness path required".into()))?;
    fs::write(
        output,
        serde_json::to_vec_pretty(
            &json!({"catalogue_root":root,"accepted":accepted,"source_refused":source_refused,
        "context_refused":context_refused,"witnesses":witnesses,"complete_source_conversion":false}),
        )?,
    )?;
    Ok(())
}

#[test]
fn byte_count_state_action_guard_is_required_bounded_and_not_projected() -> Result<(), Error> {
    let (f, spec) = state_fixture("inventory_info", 5001, &[1, 2])?;
    f.compile(&spec)?;
    for action in [
        json!(null),
        json!(""),
        json!("unknown"),
        json!("log.collect"),
        json!("x".repeat(129)),
    ] {
        let mut bad = spec.clone();
        bad["routes"][0]["context_action"] = action;
        assert!(f.compile(&bad).is_err());
    }
    let mut missing = spec.clone();
    missing["routes"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture route".into()))?
        .remove("context_action");
    assert!(f.compile(&missing).is_err());
    let mut bad = spec.clone();
    bad["routes"][2]["context_action"] = json!("log");
    assert!(f.compile(&bad).is_err());
    bad = spec.clone();
    bad["rules"][0]["target_path"] = json!("event.action");
    assert!(f.compile(&bad).is_err());
    let plan = f.compile(&spec)?;
    let source = br#"{"class_uid":5001,"activity_id":1,"raw_data_size":0}"#;
    for action in [
        None,
        Some(json!(null)),
        Some(json!("collect")),
        Some(json!(["log"])),
        Some(json!(7)),
    ] {
        let mut ctx = json!({"host":{"name":"x"},"event":{"kind":"asset"}});
        if let Some(value) = action {
            ctx["event"]["action"] = value;
        }
        let bytes = serde_json::to_vec(&ctx)?;
        let result = plan.project(source, &bytes)?;
        assert!(result.candidate.is_none());
        assert_eq!(
            serde_json::to_value(result.report.refusal)?,
            "context_action"
        );
    }
    Ok(())
}
