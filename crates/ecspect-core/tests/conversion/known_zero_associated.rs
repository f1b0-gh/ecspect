//! A real source object with zero=Info exercises explicit owner association.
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

fn object_fixture() -> Result<(Fixture, Value), Error> {
    let (f, mut spec) = fixture()?;
    let scalar = spec["rules"][0].clone();
    spec["rules"] = json!([{
        "operation":"object_paired_enumeration","association_id":"user_risk",
        "source_field":"user","source_descend":[],"source_object":"user",
        "source_id_field":"risk_level_id","source_label_field":"risk_level",
        "target_path":LEVEL,"target_label_path":LABEL,"target_unmapped_path":CODE,
        "target_object":"objects/flags","known_values":scalar["known_values"],
        "require_other_label":true,"target_validation":"supplied_context",
        "witnesses":[{"source_depth":0,"source_field":"uid","target_depth":0,"target_field":"uid"}],
        "meaning":"Preserve the observed user risk level, including known Info zero, inside the owner matched by an independent UID witness."
    }]);
    let mut owner = ecspect_core::evaluate(&f.0.join("catalogue/object.ncl"), None)?;
    owner["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("fixture fields".into()))?
        .push(json!({"path":"event.ecspect.test_risk.uid","type":"keyword"}));
    fs::write(f.0.join("catalogue/object.ncl"), nickel(&owner)?)?;
    let fields = json!({"event.ecspect.test_risk":{"cardinality":"array","fields":{
        "uid":{"cardinality":"scalar","required":true},
        "level":{"cardinality":"scalar","allowed_values":["info","low","medium","high","critical"]},
        "label":{"cardinality":"scalar"},
        "unmapped_code":{"cardinality":"scalar","allowed_values":[99]}
    }}});
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"flags","classes":["authentication","session"],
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
    Ok((f, spec))
}

fn bound(
    raw: &[u8],
    base: &[u8],
) -> std::collections::BTreeMap<String, ecspect_core::conversion::AssociationDeclaration> {
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    std::collections::BTreeMap::from([(
        "user_risk".into(),
        ecspect_core::conversion::AssociationDeclaration {
            source_sha256: hash(raw),
            context_sha256: hash(base),
            pairs: vec![ecspect_core::conversion::OccurrencePair {
                source: "/user".into(),
                target: "/event/ecspect/test_risk/0".into(),
            }],
        },
    )])
}

#[test]
fn known_zero_object_projects_with_independent_witness_and_keeps_refusals() -> Result<(), Error> {
    let (f, spec) = object_fixture()?;
    let plan = f.compile(&spec)?;
    let mut ctx = context(1);
    ctx["event"]["ecspect"]["test_risk"] = json!([{"uid":"user-one"}]);
    let base = serde_json::to_vec(&ctx)?;
    for (id, caption, level) in [
        (0, "Info", "info"),
        (1, "Low", "low"),
        (2, "Medium", "medium"),
        (3, "High", "high"),
        (4, "Critical", "critical"),
    ] {
        for label in [false, true] {
            let mut user = json!({"uid":"user-one","risk_level_id":id});
            let mut expected = ctx.clone();
            expected["event"]["ecspect"]["test_risk"][0]["level"] = json!(level);
            if label {
                user["risk_level"] = json!(caption);
                expected["event"]["ecspect"]["test_risk"][0]["label"] = json!(caption);
            }
            let raw = serde_json::to_vec(&json!({"class_uid":3002,"activity_id":1,"user":user}))?;
            let projected = plan.project_with_associations(&raw, &base, &bound(&raw, &base))?;
            let candidate = projected.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!("associated known zero: {:?}", projected.report))
            })?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert_eq!(projected.original, raw);
            assert_eq!(projected.context, base);
            let again = plan.project_with_associations(
                &raw,
                candidate.as_bytes(),
                &bound(&raw, candidate.as_bytes()),
            )?;
            assert_eq!(again.candidate.as_deref(), Some(candidate));
        }
    }
    for (user, expected) in [
        (
            json!({"uid":"user-one","risk_level_id":99,"risk_level":"vendor risk"}),
            json!({"uid":"user-one","unmapped_code":99,"label":"vendor risk"}),
        ),
        (json!({"uid":"user-one"}), json!({"uid":"user-one"})),
    ] {
        let raw = serde_json::to_vec(&json!({"class_uid":3002,"activity_id":1,"user":user}))?;
        let result = plan.project_with_associations(&raw, &base, &bound(&raw, &base))?;
        let candidate = result
            .candidate
            .ok_or_else(|| Error::Invalid("associated Other/absence refused".into()))?;
        let mut want = ctx.clone();
        want["event"]["ecspect"]["test_risk"][0] = expected;
        assert_eq!(serde_json::from_str::<Value>(&candidate)?, want);
    }
    for user in [
        json!({"uid":"user-one","risk_level_id":0,"risk_level":"Unknown"}),
        json!({"uid":"user-one","risk_level_id":99}),
        json!({"uid":"wrong-user","risk_level_id":0}),
        json!({"risk_level_id":0}),
    ] {
        let raw = serde_json::to_vec(&json!({"class_uid":3002,"activity_id":1,"user":user}))?;
        let result = plan.project_with_associations(&raw, &base, &bound(&raw, &base))?;
        assert!(
            result.candidate.is_none(),
            "invalid value/witness accepted: {user}"
        );
        assert_eq!(result.original, raw);
        assert_eq!(result.context, base);
    }
    Ok(())
}
