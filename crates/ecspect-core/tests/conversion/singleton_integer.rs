use super::*;

fn fixture(class: &str, uid: u64, shape: &str) -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let fields = json!({"event.ecspect.area":{"cardinality":shape,"fields":{
        "uas_count":{"cardinality":"scalar","minimum":0}
    }}});
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(&json!({
            "name":"area","instantiated_as":"area","roles":["target"],"fields":[
                {"path":"event.ecspect.area.uas_count","type":"long"}
            ]
        }))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(&json!({
            "name":"area","classes":["authentication","session"],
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
    let mut s = f.spec()?;
    s["source"]["class"] = json!(class);
    s["source"]["class_uid"] = json!(uid);
    // Pinned source fixtures exercise generic integer mechanics only. Aviation
    // is outside delivery scope; these synthetic identity routes do not admit it.
    s["routes"] = json!([
        {"source_activities":[1,2],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":["profiles/flags"]}},
        {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}
    ]);
    s["rules"] = json!([{
        "operation":"singleton_nonnegative_integer",
        "source_field":"unmanned_system_operating_area","source_descend":[],
        "source_object":"unmanned_system_operating_area","source_value_field":"count",
        "target_path":"event.ecspect.area.uas_count","target_object":"objects/flags",
        "meaning":"UAS count in the single source operating area, not an event count"
    }]);
    Ok((f, s))
}
fn raw(uid: u64, activity: u64, area: Value) -> Value {
    json!({"class_uid":uid,"activity_id":activity,"unmanned_system_operating_area":area})
}
fn ctx(activity: u64) -> Value {
    context(if matches!(activity, 0 | 99) {
        activity
    } else {
        1
    })
}

#[test]
fn singleton_counts_preserve_exact_tokens_and_partial_owner_on_both_source_classes()
-> Result<(), Error> {
    for (class, uid) in [
        ("drone_flights_activity", 8001),
        ("airborne_broadcast_activity", 8002),
    ] {
        let (f, spec) = fixture(class, uid, "scalar")?;
        let p = f.compile(&spec)?;
        for activity in [0, 1, 2, 99] {
            let context = serde_json::to_vec(&ctx(activity))?;
            for token in ["0", "1", "9.007199254740993e15", "9223372036854775807"] {
                let source = format!(
                    "{{\"class_uid\":{uid},\"activity_id\":{activity},\"unmanned_system_operating_area\":{{\"region\":\"qualified area\",\"count\":{token}}}}}"
                );
                let projected = p.project(source.as_bytes(), &context)?;
                let candidate = projected
                    .candidate
                    .as_ref()
                    .ok_or_else(|| Error::Invalid(format!("{:?}", projected.report)))?;
                assert!(candidate.contains(&format!("\"uas_count\":{token}")));
                assert_eq!(projected.original, source.as_bytes());
                assert_eq!(projected.context, context);
                assert_eq!(
                    projected.report.unconverted_source_attributes,
                    vec!["unmanned_system_operating_area"]
                );
                assert!(!projected.report.complete_source_conversion);
                assert!(projected.report.object_associations.is_empty());
                let again = p.project(source.as_bytes(), candidate.as_bytes())?;
                assert_eq!(again.candidate.as_deref(), Some(candidate.as_str()));
            }
        }
    }
    Ok(())
}

#[test]
fn singleton_source_absence_constraints_and_conflicts_are_atomic() -> Result<(), Error> {
    let (f, spec) = fixture("drone_flights_activity", 8001, "scalar")?;
    let p = f.compile(&spec)?;
    let context = serde_json::to_vec(&ctx(1))?;
    for area in [
        json!({"city":"Paris"}),
        json!({"country":"FR"}),
        json!({"postal_code":"75000"}),
        json!({"region":"region"}),
    ] {
        let source = serde_json::to_vec(&raw(8001, 1, area))?;
        assert_eq!(
            p.project(&source, &context)?.candidate.as_deref(),
            Some(std::str::from_utf8(&context).map_err(|e| Error::Invalid(e.to_string()))?)
        );
    }
    let no_owner = br#"{"class_uid":8001,"activity_id":1}"#;
    assert!(p.project(no_owner, &context)?.candidate.is_some());
    for area in [
        Value::Null,
        json!([]),
        json!(2),
        json!({}),
        json!({"count":1}),
        json!({"region":null,"count":1}),
        json!({"region":" ","count":1}),
        json!({"region":3,"city":"Paris","count":1}),
    ] {
        let source = serde_json::to_vec(&raw(8001, 1, area))?;
        let r = p.project(&source, &context)?;
        assert!(r.candidate.is_none(), "{:?}", r.report);
        assert_eq!(serde_json::to_value(r.report.refusal)?, "source_value");
        assert_eq!(r.original, source);
    }
    for token in ["null", "true", "-1", "0.1", "9223372036854775808", "\"1\""] {
        let source = format!(
            "{{\"class_uid\":8001,\"activity_id\":1,\"unmanned_system_operating_area\":{{\"region\":\"r\",\"count\":{token}}}}}"
        );
        assert!(p.project(source.as_bytes(), &context)?.candidate.is_none());
    }
    let source = serde_json::to_vec(&raw(8001, 1, json!({"city":"Paris","count":5})))?;
    let mut bad = ctx(1);
    bad["event"] = json!({"ecspect":{"area":{"uas_count":6}}});
    let target = serde_json::to_vec(&bad)?;
    assert!(p.project(&source, &target)?.candidate.is_none());
    assert_eq!(
        serde_json::to_value(p.project(no_owner, &target)?.report.refusal)?,
        "target_without_source"
    );
    bad["event"]["ecspect"]["area"] = json!([]);
    assert!(
        p.project(&source, &serde_json::to_vec(&bad)?)?
            .candidate
            .is_none()
    );
    let mut invalid = ctx(1);
    invalid["user"]["name"] = Value::Null;
    let r = p
        .project(&source, &serde_json::to_vec(&invalid)?)?
        .candidate;
    assert!(r.is_none());
    Ok(())
}

#[test]
fn singleton_bindings_refuse_array_owners_wrong_leaves_and_overlap() -> Result<(), Error> {
    for shape in ["array", "scalar_or_array"] {
        let (f, spec) = fixture("drone_flights_activity", 8001, shape)?;
        assert!(f.compile(&spec).is_err());
    }
    let (f, spec) = fixture("drone_flights_activity", 8001, "scalar")?;
    for (key, value) in [
        ("source_object", json!("observation")),
        ("source_value_field", json!("type_id")),
        ("source_value_field", json!("radius")),
        ("source_descend", json!(["locations"])),
    ] {
        let mut s = spec.clone();
        s["rules"][0][key] = value;
        assert!(f.compile(&s).is_err());
    }
    let mut array = spec.clone();
    array["source"]["class"] = json!("detection_finding");
    array["source"]["class_uid"] = json!(2004);
    array["routes"][0]["source_activities"] = json!([1, 2, 3]);
    array["rules"][0]["source_field"] = json!("anomaly_analyses");
    array["rules"][0]["source_descend"] = json!(["anomalies", "observations"]);
    array["rules"][0]["source_object"] = json!("observation");
    assert!(f.compile(&array).is_err());
    let mut duplicate = spec.clone();
    duplicate["rules"] = json!([spec["rules"][0], spec["rules"][0]]);
    assert!(f.compile(&duplicate).is_err());
    Ok(())
}

#[test]
fn singleton_and_event_counts_share_atomic_publication_without_merging_their_meaning()
-> Result<(), Error> {
    let (f, mut spec) = fixture("drone_flights_activity", 8001, "scalar")?;
    let mut manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    manifest["entries"].as_array_mut().ok_or_else(||Error::Invalid("fixture entries".into()))?
        .push(json!({"id":"objects/aggregation","kind":"extension_object","module":"aggregation.ncl"}));
    fs::write(f.0.join("catalogue/manifest.ncl"), nickel(&manifest)?)?;
    fs::write(
        f.0.join("catalogue/aggregation.ncl"),
        nickel(&json!({
            "name":"aggregation","instantiated_as":"aggregation","roles":["target"],
            "fields":[{"path":"event.ecspect.aggregation.count","type":"long"}]
        }))?,
    )?;
    for name in ["flags.ncl", "raw.ncl"] {
        let path = f.0.join("catalogue").join(name);
        let mut definition = ecspect_core::evaluate(&path, None)?;
        definition["schema"]["fields"]["event.ecspect.aggregation.count"] =
            json!({"cardinality":"scalar","minimum":0});
        fs::write(path, nickel(&definition)?)?;
    }
    spec["rules"].as_array_mut().ok_or_else(||Error::Invalid("fixture rules".into()))?.insert(0,json!({
        "operation":"identity_nonnegative_integer","source_field":"count","target_path":"event.ecspect.aggregation.count",
        "target_object":"objects/aggregation","meaning":"Number of events, distinct from UAS in the area"
    }));
    let p = f.compile(&spec)?;
    let mut source = raw(8001, 1, json!({"region":"r","count":7}));
    source["count"] = json!(2);
    let raw = serde_json::to_vec(&source)?;
    let context = serde_json::to_vec(&ctx(1))?;
    let r = p.project(&raw, &context)?;
    let mut expected = ctx(1);
    expected["event"] = json!({"ecspect":{"aggregation":{"count":2},"area":{"uas_count":7}}});
    assert_eq!(
        serde_json::from_str::<Value>(
            r.candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid("mixed candidate".into()))?
        )?,
        expected
    );
    assert_eq!(
        r.report.unconverted_source_attributes,
        ["unmanned_system_operating_area"]
    );
    source["unmanned_system_operating_area"]["count"] = json!(-1);
    let raw = serde_json::to_vec(&source)?;
    let r = p.project(&raw, &context)?;
    assert!(r.candidate.is_none());
    assert_eq!(r.report.refused_rule, Some(1));
    assert_eq!(r.original, raw);
    assert_eq!(r.context, context);
    Ok(())
}
