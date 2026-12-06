//! Zero is a source value, not universally the Unknown sentinel.
use super::*;

const LEVEL: &str = "event.ecspect.test_risk.level";
const LABEL: &str = "event.ecspect.test_risk.label";
const CODE: &str = "event.ecspect.test_risk.unmapped_code";

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    spec["id"] = json!("qualification.authentication.risk_level");
    spec["rules"] = json!([{
        "operation":"paired_enumeration","source_field":"risk_level_id",
        "source_label_field":"risk_level","target_path":LEVEL,
        "target_label_path":LABEL,"target_unmapped_path":CODE,"target_object":"objects/flags",
        "known_values":[{"source_id":0,"target_value":"info"},
            {"source_id":1,"target_value":"low"},{"source_id":2,"target_value":"medium"},
            {"source_id":3,"target_value":"high"},{"source_id":4,"target_value":"critical"}],
        "require_other_label":true,"target_validation":"supplied_context",
        "meaning":"Preserve the pinned source risk level in a fixture-local native domain, without inferring outcome."
    }]);
    let fields = json!({
        LEVEL:{"cardinality":"scalar","allowed_values":["info","low","medium","high","critical"]},
        LABEL:{"cardinality":"scalar"},
        CODE:{"cardinality":"scalar","allowed_values":[99]}
    });
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"test_risk","instantiated_as":"test_risk","roles":["target"],
            "fields":[{"path":LEVEL,"type":"keyword","allowed_values":["info","low","medium","high","critical"]},
                {"path":LABEL,"type":"keyword"},{"path":CODE,"type":"long"}]
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"flags","classes":["authentication","session"],
            "requirements":{"format_version":1,"domain":"identity"},
            "schema":{"format_version":1,"fields":fields,"not_together":[[LEVEL,CODE]]}
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({
            "record":"unclassified","schema":{"format_version":1,"fields":fields,"not_together":[[LEVEL,CODE]]}
        }))?,
    )?;
    Ok((f, spec))
}

#[test]
fn known_zero_scalar_projects_without_unmapped_and_preserves_replay() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for (id, caption, level) in [
        (0, "Info", "info"),
        (1, "Low", "low"),
        (2, "Medium", "medium"),
        (3, "High", "high"),
        (4, "Critical", "critical"),
    ] {
        for label in [false, true] {
            let mut source = json!({"class_uid":3002,"activity_id":1,"risk_level_id":id});
            if label {
                source["risk_level"] = json!(caption);
            }
            let raw = serde_json::to_vec(&source)?;
            let base = serde_json::to_vec(&context(1))?;
            let result = plan.project(&raw, &base)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid(format!("known zero: {:?}", result.report)))?;
            let actual: Value = serde_json::from_str(candidate)?;
            assert_eq!(actual["event"]["ecspect"]["test_risk"]["level"], level);
            assert!(
                actual["event"]["ecspect"]["test_risk"]
                    .get("unmapped_code")
                    .is_none()
            );
            assert_eq!(
                actual["event"]["ecspect"]["test_risk"].get("label"),
                label.then_some(&json!(caption))
            );
            assert_eq!(result.original, raw);
            assert_eq!(result.context, base);
            assert!(!result.report.complete_source_conversion);
            assert_eq!(
                plan.project(&raw, candidate.as_bytes())?
                    .candidate
                    .as_deref(),
                Some(candidate)
            );
        }
    }
    let base = serde_json::to_vec(&context(1))?;
    let other =
        br#"{"class_uid":3002,"activity_id":1,"risk_level_id":99,"risk_level":"custom risk"}"#;
    let result = plan.project(other, &base)?;
    let candidate: Value = serde_json::from_str(
        result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid("Other refused".into()))?,
    )?;
    assert_eq!(
        candidate["event"]["ecspect"]["test_risk"],
        json!({"label":"custom risk","unmapped_code":99})
    );
    for members in [
        json!({"risk_level_id":null}),
        json!({"risk_level_id":0,"risk_level":"Unknown"}),
        json!({"risk_level_id":99}),
        json!({"risk_level_id":99,"risk_level":" "}),
        json!({"risk_level_id":5}),
        json!({"risk_level_id":0.5}),
        json!({"risk_level_id":-1}),
    ] {
        let mut source = json!({"class_uid":3002,"activity_id":1});
        source
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture object".into()))?
            .extend(
                members
                    .as_object()
                    .ok_or_else(|| Error::Invalid("fixture members".into()))?
                    .clone(),
            );
        assert!(
            plan.project(&serde_json::to_vec(&source)?, &base)?
                .candidate
                .is_none(),
            "{source}"
        );
    }
    Ok(())
}

#[test]
fn known_zero_scalar_keeps_declaration_and_target_conflict_guards() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    for id in [0, 99] {
        let mut changed = spec.clone();
        changed["rules"][0]["known_values"][1]["source_id"] = json!(id);
        assert!(f.compile(&changed).is_err());
    }
    let plan = f.compile(&spec)?;
    let raw = br#"{"class_uid":3002,"activity_id":1,"risk_level_id":0}"#;
    for value in [
        json!({"level":"high"}),
        json!({"unmapped_code":0}),
        json!({"unmapped_code":99}),
    ] {
        let mut base = context(1);
        base["event"]["ecspect"]["test_risk"] = value;
        assert!(
            plan.project(raw, &serde_json::to_vec(&base)?)?
                .candidate
                .is_none()
        );
    }
    // Recommended source ID can be absent; do not invent Info from absence.
    let base = serde_json::to_vec(&context(1))?;
    assert_eq!(
        plan.project(br#"{"class_uid":3002,"activity_id":1}"#, &base)?
            .candidate
            .as_deref(),
        std::str::from_utf8(&base).ok()
    );
    Ok(())
}
