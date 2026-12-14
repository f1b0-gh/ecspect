use super::*;

const LABEL: &str = "event.ecspect.result.status_label";
const CODE: &str = "event.ecspect.result.unmapped_status_code";
const NATIVE: &str = "event.ecspect.result.status";

fn fixture(ecs: bool, require_other: bool) -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    spec["id"] = json!("ocsf.authentication.status");
    let target = if ecs { "event.outcome" } else { NATIVE };
    let mut rule = json!({"operation":"paired_enumeration","source_field":"status_id",
        "source_label_field":"status","target_path":target,"target_label_path":LABEL,
        "target_unmapped_path":CODE,"target_object":"objects/flags",
        "meaning":"Source-reported activity outcome, with observed label and nonclassified code retained.",
        "known_values":[{"source_id":1,"target_value":"success"},{"source_id":2,"target_value":"failure"}]});
    if require_other {
        rule["require_other_label"] = json!(true);
    }
    spec["rules"] = json!([rule]);
    let mut fields = serde_json::Map::new();
    let allowed = if ecs {
        vec!["success", "failure", "unknown"]
    } else {
        vec!["success", "failure"]
    };
    fields.insert(
        target.into(),
        json!({"cardinality":"scalar","allowed_values":allowed}),
    );
    fields.insert(LABEL.into(), json!({"cardinality":"scalar"}));
    fields.insert(
        CODE.into(),
        json!({"cardinality":"scalar","allowed_values":[0,99]}),
    );
    let mut owners = vec![
        json!({"path":LABEL,"type":"keyword"}),
        json!({"path":CODE,"type":"long"}),
    ];
    if !ecs {
        owners.push(json!({"path":NATIVE,"type":"keyword","allowed_values":["success","failure"]}));
    }
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({"name":"result",
        "instantiated_as":"result","roles":["target"],"fields":owners}))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({"name":"flags",
        "classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},
        "schema":{"format_version":1,"fields":fields}}))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({"record":"unclassified",
        "schema":{"format_version":1,"fields":fields}}))?,
    )?;
    Ok((f, spec))
}

fn candidate(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    expected: &Value,
) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    let base = serde_json::to_vec(context)?;
    let result = plan.project(&raw, &base)?;
    let output = result
        .candidate
        .as_ref()
        .ok_or_else(|| Error::Invalid(format!("status refused: {:?}", result.report)))?;
    assert_eq!(serde_json::from_str::<Value>(output)?, *expected);
    assert_eq!(result.original, raw);
    assert_eq!(result.context, base);
    assert!(!result.report.complete_source_conversion);
    let repeated = plan.project(&raw, output.as_bytes())?;
    assert_eq!(repeated.candidate.as_deref(), Some(output.as_ref()));
    Ok(())
}

#[test]
fn status_projects_known_values_into_official_ecs_without_redeclaring_it() -> Result<(), Error> {
    let (f, spec) = fixture(true, false)?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let mut ctx = context(activity);
        ctx["exact_context_number"] = json!(9007199254740993_u64);
        for (code, caption, outcome) in [(1, "Success", "success"), (2, "Failure", "failure")] {
            for with_label in [false, true] {
                let mut raw = json!({"class_uid":3002,"activity_id":activity,"status_id":code});
                let mut expected = ctx.clone();
                expected["event"]["outcome"] = json!(outcome);
                if with_label {
                    raw["status"] = json!(caption);
                    expected["event"]["ecspect"]["result"]["status_label"] = json!(caption);
                }
                candidate(&plan, &raw, &ctx, &expected)?;
            }
        }
        candidate(
            &plan,
            &json!({"class_uid":3002,"activity_id":activity}),
            &ctx,
            &ctx,
        )?;
    }
    let mut ctx = context(1);
    ctx["event"]["outcome"] = json!("failure");
    let raw = br#"{"class_uid":3002,"activity_id":1,"status_id":1}"#;
    let bytes = serde_json::to_vec(&ctx)?;
    assert!(plan.project(raw, &bytes)?.candidate.is_none());
    Ok(())
}

#[test]
fn required_other_label_refuses_atomically_without_changing_optional_rules() -> Result<(), Error> {
    let (f, optional) = fixture(false, false)?;
    let legacy = f.compile(&optional)?;
    let ctx = context(1);
    let mut expected = ctx.clone();
    expected["event"]["ecspect"]["result"]["unmapped_status_code"] = json!(99);
    candidate(
        &legacy,
        &json!({"class_uid":3002,"activity_id":1,"status_id":99}),
        &ctx,
        &expected,
    )?;
    assert!(
        serde_json::to_value(&legacy.rules()[0])?
            .get("require_other_label")
            .is_none()
    );
    let mut required = optional;
    required["rules"][0]["require_other_label"] = json!(true);
    let plan = f.compile(&required)?;
    for label in [
        None,
        Some(json!("")),
        Some(json!(" \t")),
        Some(Value::Null),
        Some(json!(42)),
    ] {
        let mut source = json!({"class_uid":3002,"activity_id":1,"status_id":99});
        if let Some(value) = label {
            source["status"] = value;
        }
        let raw = serde_json::to_vec(&source)?;
        let base = serde_json::to_vec(&ctx)?;
        let refused = plan.project(&raw, &base)?;
        assert!(refused.candidate.is_none());
        assert_eq!(refused.original, raw);
        assert_eq!(refused.context, base);
    }
    expected["event"]["ecspect"]["result"]["status_label"] = json!("Provider pending");
    candidate(
        &plan,
        &json!({"class_uid":3002,"activity_id":1,"status_id":99,"status":"Provider pending"}),
        &ctx,
        &expected,
    )?;
    let mut label_only = ctx.clone();
    label_only["event"]["ecspect"]["result"]["status_label"] = json!("Success");
    candidate(
        &plan,
        &json!({"class_uid":3002,"activity_id":1,"status":"Success"}),
        &ctx,
        &label_only,
    )?;
    Ok(())
}

#[test]
fn ecs_enum_admission_refuses_invalid_targets_values_and_unowned_auxiliaries() -> Result<(), Error>
{
    let (f, spec) = fixture(true, false)?;
    let _control = f.compile(&spec)?;
    for path in [
        "not_ecs.outcome",
        "event.duration",
        "event.category",
        "event.action",
        "process.name.text",
    ] {
        let mut bad = spec.clone();
        bad["rules"][0]["target_path"] = json!(path);
        assert!(f.compile(&bad).is_err(), "unexpected admission: {path}");
    }
    let mut bad = spec.clone();
    bad["rules"][0]["known_values"][0]["target_value"] = json!("partial");
    assert!(f.compile(&bad).is_err());
    let mut bad = spec.clone();
    bad["rules"][0]["target_label_path"] = json!("event.ecspect.other.label");
    assert!(f.compile(&bad).is_err());
    let mut raw: Value = ecspect_core::evaluate(&f.0.join("catalogue/raw.ncl"), None)?;
    raw["schema"]["fields"]["event.outcome"]["allowed_values"] = json!(["success"]);
    fs::write(f.0.join("catalogue/raw.ncl"), nickel(&raw)?)?;
    assert!(f.compile(&spec).is_err());
    Ok(())
}

fn contextual_spec(spec: &Value) -> Value {
    let mut spec = spec.clone();
    spec["rules"][0]["target_validation"] = json!("supplied_context");
    spec
}

fn target_refused(plan: &ConversionPlan, source: &Value, context: &Value) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    let bytes = serde_json::to_vec(context)?;
    let result = plan.project(&raw, &bytes)?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        "target_invalid"
    );
    assert_eq!(result.original, raw);
    assert_eq!(result.context, bytes);
    assert!(!result.report.complete_source_conversion);
    Ok(())
}

#[test]
fn contextual_status_defers_unrelated_presence_and_keeps_atomic_target_validation()
-> Result<(), Error> {
    let (f, spec) = fixture(true, true)?;
    for file in ["flags.ncl", "raw.ncl"] {
        let path = f.0.join("catalogue").join(file);
        let mut value = ecspect_core::evaluate(&path, None)?;
        value["schema"]["fields"]["event.reason"] = json!({"cardinality":"scalar"});
        value["schema"]["if_present"] = json!({"event.reason":{"fields":{
            "event.outcome":{"allowed_values":["success"]}}}});
        fs::write(path, nickel(&value)?)?;
    }
    assert!(f.compile(&spec).is_err());
    let plan = f.compile(&contextual_spec(&spec))?;
    assert_eq!(
        serde_json::to_value(&plan.rules()[0])?["target_validation"],
        "supplied_context"
    );
    for activity in [0, 1, 2, 99] {
        for (code, outcome) in [(1, "success"), (2, "failure")] {
            let source = json!({"class_uid":3002,"activity_id":activity,"status_id":code,"status":if code == 1 {"Success"} else {"Failure"}});
            let mut ctx = context(activity);
            ctx["event"]["sequence"] = json!(9007199254740993_u64);
            let mut expected = ctx.clone();
            expected["event"]["outcome"] = json!(outcome);
            expected["event"]["ecspect"]["result"]["status_label"] = source["status"].clone();
            candidate(&plan, &source, &ctx, &expected)?;
            ctx["event"]["reason"] = json!("observed context");
            if code == 1 {
                expected["event"]["reason"] = ctx["event"]["reason"].clone();
                candidate(&plan, &source, &ctx, &expected)?;
            } else {
                target_refused(&plan, &source, &ctx)?;
            }
        }
    }
    Ok(())
}

#[test]
fn contextual_status_selects_runtime_variants_without_weakening_default() -> Result<(), Error> {
    let (f, spec) = fixture(true, true)?;
    let path = f.0.join("catalogue/flags.ncl");
    let mut value = ecspect_core::evaluate(&path, None)?;
    value["schema"]["fields"]["event.reason"] = json!({"cardinality":"scalar"});
    value["schema"]["variant"] = json!({"field":"event.reason","required":false,
        "cases":{"success_only":{"fields":{"event.outcome":{"allowed_values":["success"]}}},
                 "failure_only":{"fields":{"event.outcome":{"allowed_values":["failure"]}}}}});
    fs::write(&path, nickel(&value)?)?;
    assert!(f.compile(&spec).is_err());
    let plan = f.compile(&contextual_spec(&spec))?;
    for (code, outcome, tag) in [
        (1, "success", "success_only"),
        (2, "failure", "failure_only"),
    ] {
        let source = json!({"class_uid":3002,"activity_id":1,"status_id":code});
        let mut ctx = context(1);
        ctx["event"]["reason"] = json!(tag);
        let mut expected = ctx.clone();
        expected["event"]["outcome"] = json!(outcome);
        candidate(&plan, &source, &ctx, &expected)?;
        for wrong in [
            json!(if code == 1 {
                "failure_only"
            } else {
                "success_only"
            }),
            json!("unknown_tag"),
            json!([tag]),
        ] {
            ctx["event"]["reason"] = wrong;
            target_refused(&plan, &source, &ctx)?;
        }
    }
    Ok(())
}

#[test]
fn contextual_status_still_refuses_unconditional_domains_and_target_triggered_conflicts()
-> Result<(), Error> {
    let (f, spec) = fixture(true, true)?;
    let path = f.0.join("catalogue/flags.ncl");
    let original = ecspect_core::evaluate(&path, None)?;
    for case in 0..5 {
        let mut value = original.clone();
        match case {
            0 => value["schema"]["fields"]["event.outcome"]["allowed_values"] = json!(["success"]),
            1 => value["schema"]["fields"][CODE]["maximum"] = json!(0),
            2 => {
                value["schema"]["if_present"] = json!({"event.outcome":{"fields":{"event.outcome":{"allowed_values":["success"]}}}})
            }
            3 => {
                value["schema"]["variant"] = json!({"field":"event.outcome","required":false,"cases":{"success":{"fields":{}}}})
            }
            _ => {
                value["requirements"]["fields"] =
                    json!({"event.outcome":{"type":"keyword","allowed_values":["success"]}})
            }
        }
        fs::write(&path, nickel(&value)?)?;
        let error = match f.compile(&contextual_spec(&spec)) {
            Ok(_) => {
                return Err(Error::Invalid(format!(
                    "accepted impossible status case {case}"
                )));
            }
            Err(error) => error,
        };
        assert!(error.to_string().contains("every route"), "{error}");
    }
    fs::write(&path, nickel(&original)?)?;
    let legacy = f.compile(&spec)?;
    assert!(
        serde_json::to_value(&legacy.rules()[0])?
            .get("target_validation")
            .is_none()
    );
    for invalid in [json!(null), json!(true), json!("skip_validation")] {
        let mut wrong = spec.clone();
        wrong["rules"][0]["target_validation"] = invalid;
        assert!(f.compile(&wrong).is_err());
    }
    Ok(())
}

#[test]
fn contextual_status_keeps_requirement_alternatives_on_the_complete_candidate() -> Result<(), Error>
{
    let (f, spec) = fixture(true, true)?;
    let path = f.0.join("catalogue/flags.ncl");
    let mut value = ecspect_core::evaluate(&path, None)?;
    value["schema"]["fields"]["event.reason"] = json!({"cardinality":"scalar"});
    value["requirements"]["any_of"] = json!([
        {"event.outcome":{"type":"keyword","allowed_values":["success"]}},
        {"event.outcome":{"type":"keyword","allowed_values":["failure"]},"event.reason":{"type":"keyword"}}
    ]);
    fs::write(&path, nickel(&value)?)?;
    assert!(f.compile(&spec).is_err());
    let plan = f.compile(&contextual_spec(&spec))?;
    let source = json!({"class_uid":3002,"activity_id":1,"status_id":2});
    let mut ctx = context(1);
    target_refused(&plan, &source, &ctx)?;
    ctx["event"]["reason"] = json!("observed failure context");
    let mut expected = ctx.clone();
    expected["event"]["outcome"] = json!("failure");
    candidate(&plan, &source, &ctx, &expected)?;
    // A separate required subject must remain validated after a successful edit.
    ctx.as_object_mut()
        .ok_or_else(|| Error::Invalid("context object".into()))?
        .remove("user");
    target_refused(&plan, &source, &ctx)?;
    Ok(())
}

// Append to tests/conversion/status_enumeration.rs, using its maintained fixture.
fn incident_presence_fixture() -> Result<(Fixture, Value), Error> {
    let (f, mut spec) = fixture(false, true)?;
    let reference = ecspect_core::evaluate(&f.0.join("reference/ocsf/1.9.0.ncl"), None)?;
    let source = &reference["classes"]["incident_finding"];
    assert_eq!(source["uid"], 2005);
    assert_eq!(source["attributes"]["status_id"]["requirement"], "required");
    let activities = source["attributes"]["activity_id"]["enum"]
        .as_object()
        .ok_or_else(|| Error::Invalid("incident activity vocabulary".into()))?
        .keys()
        .map(|key| {
            key.parse::<u64>()
                .map_err(|_| Error::Invalid("incident activity ID".into()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    spec["id"] = json!("ocsf.incident_finding.status");
    spec["source"]["class"] = json!("incident_finding");
    spec["source"]["class_uid"] = json!(2005);
    let known: Vec<_> = activities
        .into_iter()
        .filter(|id| !matches!(id, 0 | 99))
        .collect();
    spec["routes"] = json!([
        {"source_activities":known,"target":{"kind":"event","definition":"events/auth","activity":"create","profiles":[]}},
        {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}]);
    spec["rules"][0]["meaning"] =
        json!("Test-only incident lifecycle projection with required source ID.");
    let values = ["new", "in_progress", "on_hold", "resolved", "closed"];
    spec["rules"][0]["known_values"] = json!(
        values
            .iter()
            .enumerate()
            .map(|(index, value)| json!({"source_id":index+1,"target_value":value}))
            .collect::<Vec<_>>()
    );
    for relative in ["catalogue/raw.ncl", "catalogue/flags.ncl"] {
        let path = f.0.join(relative);
        let mut definition = ecspect_core::evaluate(&path, None)?;
        definition["schema"]["fields"][NATIVE]["allowed_values"] = json!(values);
        fs::write(path, nickel(&definition)?)?;
    }
    let record = ecspect_core::evaluate(&f.0.join("catalogue/raw.ncl"), None)?;
    fs::write(
        f.0.join("catalogue/auth.ncl"),
        nickel(&json!({
        "class":"finding","domain":"findings","compatible_event_category":["threat"],
        "activities":[{"name":"create"}],"schema":record["schema"]}))?,
    )?;
    let path = f.0.join("catalogue/object.ncl");
    let mut definition = ecspect_core::evaluate(&path, None)?;
    let owner = definition["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("owner fields".into()))?
        .iter_mut()
        .find(|f| f["path"] == NATIVE)
        .ok_or_else(|| Error::Invalid("native owner".into()))?;
    owner["allowed_values"] = json!(values);
    fs::write(path, nickel(&definition)?)?;
    Ok((f, spec))
}

#[test]
fn required_enumeration_source_id_refuses_absence_even_with_label_or_target() -> Result<(), Error> {
    let (f, spec) = incident_presence_fixture()?;
    let plan = f.compile(&spec)?;
    for source in [
        json!({"class_uid":2005,"activity_id":1}),
        json!({"class_uid":2005,"activity_id":1,"status":"New"}),
        json!({"class_uid":2005,"activity_id":1,"status_id":null}),
    ] {
        for base in [
            json!({"ecspect":{"class":"finding","activity":"create"},"event":{"sequence":9007199254740993_u64,"outcome":"unknown"}}),
            json!({"ecspect":{"class":"finding","activity":"create"},"event":{"ecspect":{"result":{"status":"new"}}}}),
        ] {
            let raw = serde_json::to_vec(&source)?;
            let context = serde_json::to_vec(&base)?;
            let result = plan.project(&raw, &context)?;
            assert!(
                result.candidate.is_none(),
                "required source ID absence was accepted"
            );
            assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
            assert_eq!(result.original, raw);
            assert_eq!(result.context, context);
        }
    }
    Ok(())
}

#[test]
fn required_enumeration_presence_is_compiled_and_valid_incident_codes_still_project()
-> Result<(), Error> {
    let (f, spec) = incident_presence_fixture()?;
    let plan = f.compile(&spec)?;
    fs::remove_file(f.0.join("reference/ocsf/1.9.0.ncl"))?;
    let base = json!({"ecspect":{"class":"finding","activity":"create"},"event":{"sequence":9007199254740993_u64,"outcome":"unknown"}});
    for (code, status) in [(1, "new"), (3, "on_hold"), (5, "closed")] {
        let mut expected = base.clone();
        expected["event"]["ecspect"]["result"]["status"] = json!(status);
        candidate(
            &plan,
            &json!({"class_uid":2005,"activity_id":1,"status_id":code}),
            &base,
            &expected,
        )?;
    }
    let context = serde_json::to_vec(&base)?;
    let missing = plan.project(br#"{"class_uid":2005,"activity_id":1}"#, &context)?;
    assert!(missing.candidate.is_none());
    assert_eq!(
        serde_json::to_value(missing.report.refusal)?,
        "source_value"
    );
    Ok(())
}
