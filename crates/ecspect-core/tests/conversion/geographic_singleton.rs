use super::*;
use ecspect_core::conversion::Refusal;

fn fixture() -> Result<(Fixture, Value), Error> {
    let (f, mut spec) = super::geographic::fixture()?;
    let rule = spec["rules"][0]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("rule".into()))?;
    rule.insert("operation".into(), json!("singleton_geographic"));
    rule.remove("association_id");
    rule.remove("witnesses");
    Ok((f, spec))
}

#[test]
fn singleton_geographic_projects_without_witness_or_existing_target_owner() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let context = serde_json::to_vec(&context(1))?;
    for (members, expected) in [
        (
            r#""lat":48.000000000000000001,"long":2.0"#,
            r#""location":[2.0,48.000000000000000001]"#,
        ),
        (
            r#""coordinates":[2.0,48.000000000000000001]"#,
            r#""location":[2.0,48.000000000000000001]"#,
        ),
        (r#""lat":-0.0"#, r#""latitude":"-0.0""#),
        (
            r#""long":1e-999999999999999999"#,
            r#""longitude":"1e-999999999999999999""#,
        ),
    ] {
        let raw = format!(
            r#"{{"class_uid":3002,"activity_id":1,"src_endpoint":{{"location":{{"city":"Paris",{members}}}}}}}"#
        );
        let result = plan.project(raw.as_bytes(), &context)?;
        let candidate = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?;
        assert!(candidate.contains(expected), "{candidate}");
        assert!(result.report.object_associations.is_empty());
        assert_eq!(result.original, raw.as_bytes());
        let replay = plan.project(raw.as_bytes(), candidate.as_bytes())?;
        assert_eq!(replay.candidate.as_deref(), Some(candidate));
    }
    Ok(())
}

#[test]
fn singleton_geographic_absence_and_source_constraints_are_explicit() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let context = serde_json::to_vec(&context(1))?;
    for extra in [
        "",
        r#", "src_endpoint":{}"#,
        r#", "src_endpoint":{"location":{"city":"Paris"}}"#,
    ] {
        let raw = format!(r#"{{"class_uid":3002,"activity_id":1{extra}}}"#);
        assert_eq!(
            plan.project(raw.as_bytes(), &context)?.candidate.as_deref(),
            std::str::from_utf8(&context).ok()
        );
    }
    for extra in [
        r#""src_endpoint":null"#,
        r#""src_endpoint":[{"location":{"city":"Paris","lat":0}}]"#,
        r#""src_endpoint":{"location":null}"#,
        r#""src_endpoint":{"location":{"lat":48,"long":2}}"#,
        r#""src_endpoint":{"location":{"city":" ","lat":48}}"#,
        r#""src_endpoint":{"location":{"city":"Paris","lat":null}}"#,
        r#""src_endpoint":{"location":{"city":"Paris","lat":91}}"#,
        r#""src_endpoint":{"location":{"city":"Paris","coordinates":[2,48],"lat":47}}"#,
    ] {
        let raw = format!(r#"{{"class_uid":3002,"activity_id":1,{extra}}}"#);
        let result = plan.project(raw.as_bytes(), &context)?;
        assert!(result.candidate.is_none(), "{raw}");
        assert!(
            matches!(result.report.refusal, Some(Refusal::SourceValue)),
            "{:?}",
            result.report
        );
    }
    Ok(())
}

#[test]
fn singleton_geographic_conflicts_refuse_all_other_writes() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("rules".into()))?
        .push(f.spec()?["rules"][0].clone());
    let plan = f.compile(&spec)?;
    for geo in [
        json!({"location":[3,48]}),
        json!({"ecspect":{"partial_coordinates":{"latitude":"48"}}}),
        json!(null),
    ] {
        let mut ctx = context(1);
        ctx["source"] = json!({"geo":geo});
        let bytes = serde_json::to_vec(&ctx)?;
        let raw = br#"{"class_uid":3002,"activity_id":1,"is_mfa":true,"src_endpoint":{"location":{"city":"Paris","lat":48,"long":2}}}"#;
        let result = plan.project(raw, &bytes)?;
        assert!(result.candidate.is_none(), "{:?}", result.report);
        assert_eq!(result.context, bytes);
    }
    Ok(())
}

#[test]
fn singleton_geographic_rejects_array_targets_and_unrelated_auxiliary_paths() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    assert!(f.compile(&spec).is_ok());
    let mut wrong = spec.clone();
    wrong["rules"][0]["target_latitude_path"] =
        json!("destination.geo.ecspect.partial_coordinates.latitude");
    assert!(f.compile(&wrong).is_err());
    for name in ["flags.ncl", "raw.ncl"] {
        let path = f.0.join("catalogue").join(name);
        let mut definition = ecspect_core::evaluate(&path, None)?;
        definition["schema"]["fields"]["source"]["cardinality"] = json!("array");
        fs::write(path, nickel(&definition)?)?;
    }
    assert!(f.compile(&spec).is_err());
    Ok(())
}
