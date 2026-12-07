//! The 1.10 top-level finding assessment is independent of historical profile evidence.
#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{ConversionPlan, OcsfRelease},
};
use serde_json::{Value, json};
use std::path::PathBuf;
#[path = "support/finding_context.rs"]
mod fixture;
const FINDINGS: [(&str, u64); 4] = [
    ("application_security_posture_finding", 2007),
    ("compliance_finding", 2003),
    ("iam_analysis_finding", 2008),
    ("vulnerability_finding", 2002),
];
fn candidate(plan: &ConversionPlan, raw: &[u8], context: &Value) -> Result<Option<Value>, Error> {
    let input = serde_json::to_vec(context)?;
    let result = plan.project(raw, &input)?;
    assert_eq!(result.original, raw);
    assert_eq!(result.context, input);
    assert!(!result.report.complete_source_conversion);
    result
        .candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Error::from)
}
fn verify(
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
    expected: &Value,
) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    assert_eq!(candidate(plan, &raw, context)?.as_ref(), Some(expected));
    assert_eq!(candidate(plan, &raw, expected)?.as_ref(), Some(expected));
    Ok(())
}
fn decimal_boundaries(plan: &ConversionPlan, class: &str, uid: u64) -> Result<(), Error> {
    let context = fixture::context(class, 1);
    let read = |token: &str, supplied: &Value| {
        let raw = format!(r#"{{"class_uid":{uid},"activity_id":1,"risk_score":{token}}}"#);
        candidate(plan, raw.as_bytes(), supplied)
    };
    for (token, canonical) in [
        ("-9223372036854775809", "-9223372036854775809".to_owned()),
        ("1e32765", format!("1{}", "0".repeat(32765))),
    ] {
        let mut expected = context.clone();
        expected["event"]["ecspect"]["security_control"] =
            json!({"reported_risk_score_decimal":canonical});
        assert_eq!(read(token, &context)?.as_ref(), Some(&expected));
        assert_eq!(read(token, &expected)?.as_ref(), Some(&expected));
    }
    for token in ["1e32766", "-1e32765", "1.0000000000000000001", "true"] {
        assert!(read(token, &context)?.is_none(), "{class}: {token}");
    }
    for supplied in [
        json!({"reported_risk_score_decimal":"16777217"}),
        json!({"reported_risk_score":16777217,"reported_risk_score_decimal":"16777217"}),
    ] {
        let mut conflict = context.clone();
        conflict["event"]["ecspect"]["security_control"] = supplied;
        assert!(read("16777217", &conflict)?.is_none());
    }
    for fields in [
        r#""risk_level_id":99"#,
        r#""risk_level_id":3,"risk_level":"as reported""#,
        r#""risk_level_id":5"#,
    ] {
        let raw = format!(r#"{{"class_uid":{uid},"activity_id":1,{fields}}}"#);
        assert!(candidate(plan, raw.as_bytes(), &context)?.is_none());
    }
    Ok(())
}
#[test]
fn exact_finding_risk_is_release_and_owner_bound() -> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let catalogue = Catalogue::load(&root)?;
    let names = FINDINGS.map(|(class, _)| format!("ocsf.{class}.reported_risk_assessment"));
    let ids = names.each_ref().map(String::as_str);
    let old = ConversionPlan::load_many_for_release(&catalogue, &ids, OcsfRelease::V1_9_0)?;
    let new = ConversionPlan::load_many_for_release(&catalogue, &ids, OcsfRelease::V1_10_0)?;
    for (((class, uid), old), new) in FINDINGS.into_iter().zip(&old).zip(&new) {
        assert_eq!(new.identity().source.class_uid, uid);
        assert_eq!(old.identity().source.class_uid, uid);
        decimal_boundaries(new, class, uid)?;
        for activity in [0, 1, 2, 3, 99] {
            let ctx = fixture::context(class, activity);
            let base = json!({"class_uid":uid,"activity_id":activity});
            verify(new, &base, &ctx, &ctx)?;
            for (score, text) in [
                (16_777_216, ""),
                (16_777_217, "high? 🦀\n"),
                (-1, " source "),
                (i64::MIN, "min"),
                (i64::MAX, "max"),
            ] {
                let mut src = base.clone();
                src["risk_details"] = json!(text);
                src["risk_score"] = json!(score);
                let mut owned = ctx.clone();
                owned["event"]["ecspect"]["security_control"] =
                    json!({"risk_details":text,"reported_risk_score":score});
                verify(new, &src, &ctx, &owned)?;
                verify(old, &src, &ctx, &ctx)?;
            }
            for (code, label, partial) in [
                (0, None, json!({"risk_level":"info"})),
                (
                    3,
                    Some("High"),
                    json!({"risk_level":"high","risk_level_label":"High"}),
                ),
                (
                    99,
                    Some("vendor"),
                    json!({"risk_unmapped_code":99,"risk_level_label":"vendor"}),
                ),
            ] {
                let mut src = base.clone();
                src["risk_level_id"] = json!(code);
                if let Some(label) = label {
                    src["risk_level"] = json!(label);
                }
                let mut owned = ctx.clone();
                owned["event"]["ecspect"]["security_control"] = partial;
                verify(new, &src, &ctx, &owned)?;
            }
            let raw = format!(
                r#"{{"class_uid":{uid},"activity_id":{activity},"risk_score":18446744073709551617}}"#
            );
            let mut large = ctx.clone();
            large["event"]["ecspect"]["security_control"] =
                json!({"reported_risk_score_decimal":"18446744073709551617"});
            assert_eq!(candidate(new, raw.as_bytes(), &ctx)?, Some(large));
            for (field, bad) in [
                ("risk_score", json!(0.5)),
                ("risk_score", json!("16777217")),
                ("risk_score", Value::Null),
                ("risk_score", json!([])),
                ("risk_details", json!({})),
                ("risk_details", Value::Null),
            ] {
                let mut src = base.clone();
                src[field] = bad;
                assert!(candidate(new, &serde_json::to_vec(&src)?, &ctx)?.is_none());
            }
            let mut conflict = ctx.clone();
            conflict["event"]["ecspect"]["security_control"] = json!({"reported_risk_score":5});
            assert!(candidate(new, &serde_json::to_vec(&base)?, &conflict)?.is_none());
            let mut foreign = base.clone();
            foreign["class_uid"] = json!(1001);
            foreign["risk_score"] = json!(1);
            assert!(candidate(new, &serde_json::to_vec(&foreign)?, &ctx)?.is_none());
        }
        println!("{}", serde_json::to_string(new.identity())?);
    }
    Ok(())
}
