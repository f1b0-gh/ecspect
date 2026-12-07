//! Mechanics only: maintained finding routes are qualified separately.
use super::*;
const CODE: &str = "event.ecspect.compliance.status_code";

fn fixture(class: &str, uid: u64) -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let fields = json!({"event.ecspect.compliance":{"cardinality":"scalar","fields":{
        "status_code":{"cardinality":"scalar"},"control":{"cardinality":"scalar"},
        "description":{"cardinality":"scalar"},"other_code":{"cardinality":"scalar"}
    }}});
    let owner_fields = ["status_code", "control", "description", "other_code"]
        .map(|leaf| json!({"path":format!("event.ecspect.compliance.{leaf}"),"type":"keyword"}));
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"compliance","instantiated_as":"compliance","roles":["target"],
            "fields":owner_fields
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"compliance","classes":["authentication","session"],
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
    let mut spec = f.spec()?;
    spec["id"] = json!(format!("ocsf.{class}.compliance_code"));
    spec["source"]["class"] = json!(class);
    spec["source"]["class_uid"] = json!(uid);
    spec["routes"] = json!([
        {"source_activities":[1,2,3],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":["profiles/flags"]}},
        {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}
    ]);
    spec["rules"] = json!([{
        "operation":"singleton_string","source_field":"compliance","source_descend":[],
        "source_object":"compliance","source_value_field":"status_code", "target_path":CODE,
        "target_object":"objects/flags","owner_witness":{"source_field":"control","target_field":"control"},
        "meaning":"Preserve the parent compliance code. Fresh owner or matching control; no inferred outcome."
    }]);
    Ok((f, spec))
}
fn ctx(activity: u64) -> Value {
    context(if matches!(activity, 0 | 99) {
        activity
    } else {
        1
    })
}
fn raw(uid: u64, activity: u64, owner: Value) -> Value {
    json!({"class_uid":uid,"activity_id":activity,"compliance":owner})
}

#[test]
fn compliance_text_without_control_creates_only_the_scalar_owner_and_replays() -> Result<(), Error>
{
    for (class, uid) in [
        ("application_security_posture_finding", 2007),
        ("compliance_finding", 2003),
        ("security_finding", 2001),
    ] {
        let (f, spec) = fixture(class, uid)?;
        let plan = f.compile(&spec)?;
        for activity in [0, 1, 2, 3, 99] {
            for text in ["", "0", "00403", "0x18", "AccessDenied", "réussi ✓", " 0 "] {
                let input = serde_json::to_vec(&raw(uid, activity, json!({"status_code":text})))?;
                let mut base = ctx(activity);
                base["event"]["duration"] = json!(9007199254740993u64);
                let bytes = serde_json::to_vec(&base)?;
                let result = plan.project(&input, &bytes)?;
                let candidate = result
                    .candidate
                    .as_deref()
                    .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
                let mut expected = base;
                expected["event"]["ecspect"]["compliance"] = json!({"status_code":text});
                assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
                assert_eq!(result.original, input);
                assert_eq!(result.context, bytes);
                assert!(!result.report.complete_source_conversion);
                let replay = plan.project(&input, candidate.as_bytes())?;
                assert_eq!(replay.candidate.as_deref(), Some(candidate));
            }
        }
    }
    Ok(())
}

#[test]
fn compliance_existing_facts_require_matching_control_and_are_never_overwritten()
-> Result<(), Error> {
    let (f, spec) = fixture("compliance_finding", 2003)?;
    let plan = f.compile(&spec)?;
    let input = serde_json::to_vec(&raw(2003, 1, json!({"control":"AC-1","status_code":"000"})))?;
    let mut base = ctx(1);
    base["event"]["ecspect"]["compliance"] = json!({"control":"AC-1","description":"independent"});
    let base_bytes = serde_json::to_vec(&base)?;
    let result = plan.project(&input, &base_bytes)?;
    let candidate = result
        .candidate
        .as_deref()
        .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
    base["event"]["ecspect"]["compliance"]["status_code"] = json!("000");
    assert_eq!(serde_json::from_str::<Value>(candidate)?, base);
    for owner in [
        json!({"control":"other"}),
        json!({"description":"unidentified"}),
        json!({"control":""}),
        json!({"control":" "}),
    ] {
        let mut foreign = ctx(1);
        foreign["event"]["ecspect"]["compliance"] = owner;
        let bytes = serde_json::to_vec(&foreign)?;
        let result = plan.project(&input, &bytes)?;
        assert!(result.candidate.is_none(), "{:?}", result.report);
        assert_eq!(result.original, input);
        assert_eq!(result.context, bytes);
    }
    for source in [
        json!({"status_code":"000"}),
        json!({"control":"","status_code":"000"}),
    ] {
        let input = serde_json::to_vec(&raw(2003, 1, source))?;
        let base_bytes = serde_json::to_vec(&base)?;
        let result = plan.project(&input, &base_bytes)?;
        assert!(
            result.candidate.is_none(),
            "existing equal code is not proof for other facts"
        );
    }
    Ok(())
}

#[test]
fn compliance_absence_wrong_types_and_conflicts_never_publish_partial_values() -> Result<(), Error>
{
    let (f, spec) = fixture("compliance_finding", 2003)?;
    let plan = f.compile(&spec)?;
    let base = serde_json::to_vec(&ctx(1))?;
    let missing = plan.project(br#"{"class_uid":2003,"activity_id":1}"#, &base)?;
    assert_eq!(
        serde_json::to_value(missing.report.refusal)?,
        "source_value"
    );
    assert!(missing.candidate.is_none());
    let (optional_fixture, optional_spec) = fixture("security_finding", 2001)?;
    let optional_plan = optional_fixture.compile(&optional_spec)?;
    assert!(
        optional_plan
            .project(br#"{"class_uid":2001,"activity_id":1}"#, &base)?
            .candidate
            .is_some()
    );
    {
        let source = raw(2003, 1, json!({}));
        let input = serde_json::to_vec(&source)?;
        let result = plan.project(&input, &base)?;
        assert_eq!(
            result.candidate.as_deref(),
            Some(std::str::from_utf8(&base).map_err(|e| Error::Invalid(e.to_string()))?)
        );
    }
    for code in [
        Value::Null,
        json!(0),
        json!(true),
        json!([]),
        json!(["x"]),
        json!({}),
    ] {
        let input = serde_json::to_vec(&raw(2003, 1, json!({"status_code":code})))?;
        let result = plan.project(&input, &base)?;
        assert!(result.candidate.is_none());
        assert_eq!(result.original, input);
        assert_eq!(result.context, base);
    }
    for owner in [
        Value::Null,
        json!([]),
        json!([{"status_code":"0"}]),
        json!(1),
        json!("x"),
    ] {
        assert!(
            plan.project(&serde_json::to_vec(&raw(2003, 1, owner))?, &base)?
                .candidate
                .is_none()
        );
    }
    let mut existing = ctx(1);
    existing["event"]["ecspect"]["compliance"] = json!({"status_code":"different"});
    for source in [json!({}), json!({"status_code":"0"})] {
        let input = serde_json::to_vec(&raw(2003, 1, source))?;
        assert!(
            plan.project(&input, &serde_json::to_vec(&existing)?)?
                .candidate
                .is_none()
        );
    }
    Ok(())
}

#[test]
fn compliance_late_invalid_projection_discards_all_changes() -> Result<(), Error> {
    let (f, mut spec) = fixture("compliance_finding", 2003)?;
    spec["rules"].as_array_mut().ok_or_else(||Error::Invalid("rules expected".into()))?.push(json!({
        "operation":"identity_string","source_field":"status_code",
        "target_path":"event.ecspect.compliance.other_code","target_object":"objects/flags",
        "meaning":"Independent reported event code, only for transactional fixture qualification"
    }));
    let plan = f.compile(&spec)?;
    let raw=br#"{"class_uid":2003,"activity_id":1,"compliance":{"status_code":"001"},"status_code":12}"#;
    let base = serde_json::to_vec(&ctx(1))?;
    let result = plan.project(raw, &base)?;
    assert!(result.candidate.is_none());
    assert_eq!(result.original, raw);
    assert_eq!(result.context, base);
    Ok(())
}

#[test]
fn compliance_admission_requires_scalar_owners_text_leaves_and_independent_witness()
-> Result<(), Error> {
    let (f, spec) = fixture("compliance_finding", 2003)?;
    f.compile(&spec)?;
    for (field, value) in [
        ("source_object", json!("trace")),
        ("source_value_field", json!("status_id")),
        ("source_descend", json!(["assessments"])),
        (
            "owner_witness",
            json!({"source_field":"status_code","target_field":"control"}),
        ),
        (
            "owner_witness",
            json!({"source_field":"control","target_field":"status_code"}),
        ),
        (
            "owner_witness",
            json!({"source_field":"checks","target_field":"control"}),
        ),
        (
            "owner_witness",
            json!({"source_field":"control","target_field":"missing"}),
        ),
    ] {
        let mut bad = spec.clone();
        bad["rules"][0][field] = value;
        assert!(f.compile(&bad).is_err(), "accepted invalid {field}");
    }
    let mut dependent = spec.clone();
    dependent["rules"].as_array_mut().ok_or_else(|| Error::Invalid("rules".into()))?.push(json!({
        "operation":"identity_string","source_field":"status_code",
        "target_path":"event.ecspect.compliance.control","target_object":"objects/flags","meaning":"must not manufacture identity"
    }));
    assert!(f.compile(&dependent).is_err());
    for path in ["catalogue/flags.ncl", "catalogue/raw.ncl"] {
        let original = fs::read_to_string(f.0.join(path))?;
        let modified =
            original.replacen("\"cardinality\"=\"scalar\"", "\"cardinality\"=\"array\"", 1);
        assert_ne!(original, modified);
        fs::write(f.0.join(path), modified)?;
        assert!(f.compile(&spec).is_err());
        fs::write(f.0.join(path), original)?;
    }
    Ok(())
}
