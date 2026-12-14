use super::*;

const DETAIL: &str = "event.ecspect.remediation.result_detail";
const LABEL: &str = "event.ecspect.remediation.status_label";
const CODE: &str = "event.ecspect.remediation.unmapped_status_code";

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    spec["id"] = json!("ocsf.remediation_activity.status");
    spec["source"]["class"] = json!("remediation_activity");
    spec["source"]["class_uid"] = json!(7001);
    spec["routes"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture routes".into()))?
        .retain(|r| r["source_activities"] != json!([7]));
    spec["rules"] = json!([{
        "operation":"paired_enumeration", "source_field":"status_id",
        "source_label_field":"status", "target_path":"event.outcome",
        "target_label_path":LABEL, "target_unmapped_path":CODE,
        "target_object":"objects/flags", "require_other_label":true,
        "known_values":[{"source_id":1,"target_value":"success"},
            {"source_id":2,"target_value":"failure"}],
        "native_detail":{"target_path":DETAIL,"known_values":[
            {"source_id":3,"target_value":"does_not_exist"},
            {"source_id":4,"target_value":"partial"},
            {"source_id":5,"target_value":"unsupported"},
            {"source_id":6,"target_value":"error"}]},
        "meaning":"Preserve detailed remediation results without inferring a binary outcome."
    }]);
    let fields = json!({
        "event.outcome":{"cardinality":"scalar","allowed_values":["success","failure","unknown"]},
        DETAIL:{"cardinality":"scalar","allowed_values":["does_not_exist","partial","unsupported","error"]},
        LABEL:{"cardinality":"scalar"},
        CODE:{"cardinality":"scalar","allowed_values":[0,99]}
    });
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"remediation", "instantiated_as":"remediation", "roles":["target"],
            "fields":[{"path":DETAIL,"type":"keyword","allowed_values":["does_not_exist","partial","unsupported","error"]},
                {"path":LABEL,"type":"keyword"},{"path":CODE,"type":"long"}]
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"flags","classes":["authentication","session"],
            "requirements":{"format_version":1,"domain":"identity"},
            "schema":{"format_version":1,"fields":fields,"not_together":[[DETAIL,CODE]]}
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({
            "record":"unclassified","schema":{"format_version":1,"fields":fields,"not_together":[[DETAIL,CODE]]}
        }))?,
    )?;
    Ok((f, spec))
}

fn check(
    plan: &ConversionPlan,
    source: &Value,
    ctx: &Value,
    expected: &Value,
) -> Result<Value, Error> {
    let raw = serde_json::to_vec(source)?;
    let base = serde_json::to_vec(ctx)?;
    let result = plan.project(&raw, &base)?;
    let candidate = result.candidate.as_ref().ok_or_else(|| {
        Error::Invalid(format!(
            "unexpected remediation refusal: {:?}",
            result.report
        ))
    })?;
    assert_eq!(serde_json::from_str::<Value>(candidate)?, *expected);
    assert_eq!(result.original, raw);
    assert_eq!(result.context, base);
    assert!(!result.report.complete_source_conversion);
    let repeated = plan.project(&raw, candidate.as_bytes())?;
    assert_eq!(repeated.candidate.as_deref(), Some(candidate.as_ref()));
    Ok(serde_json::to_value(result.report)?)
}

#[test]
fn remediation_partitions_known_results_and_preserves_independent_outcome() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 99] {
        let mut ctx = context(activity);
        ctx["exact_context_number"] = json!(9007199254740993_u64);
        for (id, caption, value) in [(1, "Success", "success"), (2, "Failure", "failure")] {
            for label in [false, true] {
                let mut source = json!({"class_uid":7001,"activity_id":activity,"status_id":id});
                let mut expected = ctx.clone();
                expected["event"]["outcome"] = json!(value);
                if label {
                    source["status"] = json!(caption);
                    expected["event"]["ecspect"]["remediation"]["status_label"] = json!(caption);
                }
                let report = check(&plan, &source, &ctx, &expected)?;
                assert_eq!(report["rules"][0]["targets"][0]["effect"], "map");
            }
        }
        for (id, caption, value) in [
            (3, "Does Not Exist", "does_not_exist"),
            (4, "Partial", "partial"),
            (5, "Unsupported", "unsupported"),
            (6, "Error", "error"),
        ] {
            for outcome in [None, Some("unknown"), Some("success"), Some("failure")] {
                let mut independent = ctx.clone();
                if let Some(value) = outcome {
                    independent["event"]["outcome"] = json!(value);
                }
                let source = json!({"class_uid":7001,"activity_id":activity,"status_id":id,"status":caption});
                let mut expected = independent.clone();
                expected["event"]["ecspect"]["remediation"] =
                    json!({"result_detail":value,"status_label":caption});
                let report = check(&plan, &source, &independent, &expected)?;
                assert_eq!(
                    report["rules"][0]["targets"][0]["effect"],
                    if outcome.is_some() {
                        "context_preserved"
                    } else {
                        "absent"
                    }
                );
            }
        }
    }
    Ok(())
}

#[test]
fn remediation_absent_unknown_and_other_do_not_claim_an_outcome_projection() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let mut ctx = context(1);
    ctx["event"]["outcome"] = json!("success");
    for (id, label) in [
        (None, None),
        (None, Some("source-only-label")),
        (Some(0), None),
        (Some(0), Some("Unknown")),
        (Some(99), Some("Vendor pending")),
    ] {
        let mut source = json!({"class_uid":7001,"activity_id":1});
        let mut expected = ctx.clone();
        if let Some(id) = id {
            source["status_id"] = json!(id);
            expected["event"]["ecspect"]["remediation"]["unmapped_status_code"] = json!(id);
        }
        if let Some(label) = label {
            source["status"] = json!(label);
            expected["event"]["ecspect"]["remediation"]["status_label"] = json!(label);
        }
        let report = check(&plan, &source, &ctx, &expected)?;
        assert_eq!(
            report["rules"][0]["targets"][0]["effect"],
            "context_preserved"
        );
        if id.is_none() && label.is_none() {
            assert_eq!(report["rules"][0]["effect"], "context_preserved");
        }
    }
    Ok(())
}

fn refused(plan: &ConversionPlan, source: &Value, ctx: &Value, reason: &str) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    let base = serde_json::to_vec(ctx)?;
    let result = plan.project(&raw, &base)?;
    assert!(result.candidate.is_none());
    assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
    assert_eq!(result.original, raw);
    assert_eq!(result.context, base);
    Ok(())
}

#[test]
fn remediation_rejects_bad_pairs_and_conflicting_destinations_atomically() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = context(1);
    for (id, label) in [
        (json!(7), None),
        (Value::Null, None),
        (json!(true), None),
        (json!("4"), None),
        (json!(4), Some(json!("Failure"))),
        (json!(99), None),
        (json!(99), Some(json!(" \t"))),
        (json!(0), Some(json!("Success"))),
        (json!(3), Some(Value::Null)),
    ] {
        let mut source = json!({"class_uid":7001,"activity_id":1,"status_id":id});
        if let Some(label) = label {
            source["status"] = label;
        }
        refused(&plan, &source, &ctx, "source_value")?;
    }
    for (id, leaf, value) in [
        (1, "result_detail", json!("partial")),
        (4, "unmapped_status_code", json!(0)),
        (99, "result_detail", json!("error")),
        (4, "result_detail", json!("error")),
    ] {
        let mut base = ctx.clone();
        base["event"]["ecspect"]["remediation"][leaf] = value;
        let mut source = json!({"class_uid":7001,"activity_id":1,"status_id":id});
        if id == 99 {
            source["status"] = json!("Vendor");
        }
        refused(&plan, &source, &base, "target_conflict")?;
    }
    let mut base = ctx.clone();
    base["event"]["outcome"] = json!("failure");
    refused(
        &plan,
        &json!({"class_uid":7001,"activity_id":1,"status_id":1}),
        &base,
        "target_conflict",
    )?;
    base = ctx;
    base["event"]["ecspect"]["remediation"]["status_label"] = json!("Partial");
    refused(
        &plan,
        &json!({"class_uid":7001,"activity_id":1,"status_id":4}),
        &base,
        "target_without_source",
    )?;
    Ok(())
}

#[test]
fn remediation_preserved_context_remains_subject_to_complete_native_validation() -> Result<(), Error>
{
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let source = json!({"class_uid":7001,"activity_id":1,"status_id":4});
    for value in [json!("partial"), json!(42), json!(true), Value::Null] {
        let mut ctx = context(1);
        ctx["event"]["outcome"] = value;
        refused(&plan, &source, &ctx, "target_invalid")?;
    }
    let mut ctx = context(1);
    ctx["event"] = json!([]);
    refused(&plan, &source, &ctx, "representation")?;
    Ok(())
}

#[test]
fn remediation_admission_checks_the_full_partition_and_detail_owner() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    f.compile(&spec)?;
    let mut missing = spec.clone();
    missing["rules"][0]["native_detail"]["known_values"] = json!([]);
    assert!(f.compile(&missing).is_err());
    for (key, value) in [
        ("source_id", json!(1)),
        ("source_id", json!(99)),
        ("source_id", json!(7)),
        ("target_value", json!("invented")),
    ] {
        let mut changed = spec.clone();
        changed["rules"][0]["native_detail"]["known_values"][0][key] = value;
        assert!(f.compile(&changed).is_err());
    }
    for target in [
        "event.outcome",
        LABEL,
        "event.ecspect.remediation.undeclared",
    ] {
        let mut changed = spec.clone();
        changed["rules"][0]["native_detail"]["target_path"] = json!(target);
        assert!(f.compile(&changed).is_err());
    }
    let mut missing = spec.clone();
    missing["rules"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture rule".into()))?
        .remove("native_detail");
    assert!(f.compile(&missing).is_err());
    // An owner vocabulary is insufficient if just one selected route excludes
    // a detail value. Removing detail-branch route admission must fail here.
    let mut record = ecspect_core::evaluate(&f.0.join("catalogue/raw.ncl"), None)?;
    record["schema"]["fields"][DETAIL]["allowed_values"] = json!(["partial"]);
    fs::write(f.0.join("catalogue/raw.ncl"), nickel(&record)?)?;
    assert!(f.compile(&spec).is_err());
    Ok(())
}

#[test]
fn remediation_detail_requires_an_ecs_primary_even_when_native_fields_are_valid()
-> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    let path = "event.ecspect.remediation.primary_result";
    let mut owner = ecspect_core::evaluate(&f.0.join("catalogue/object.ncl"), None)?;
    owner["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture fields".into()))?
        .push(json!({"path":path,"type":"keyword","allowed_values":["success","failure"]}));
    fs::write(f.0.join("catalogue/object.ncl"), nickel(&owner)?)?;
    for file in ["catalogue/flags.ncl", "catalogue/raw.ncl"] {
        let mut value = ecspect_core::evaluate(&f.0.join(file), None)?;
        value["schema"]["fields"][path] =
            json!({"cardinality":"scalar","allowed_values":["success","failure"]});
        fs::write(f.0.join(file), nickel(&value)?)?;
    }
    f.compile(&spec)?;
    spec["rules"][0]["target_path"] = json!(path);
    assert!(matches!(f.compile(&spec), Err(Error::Invalid(reason))
        if reason.contains("native detail requires an ECS main target")));
    Ok(())
}
