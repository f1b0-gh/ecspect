use super::*;
use ecspect_core::conversion::{AssociationDeclaration, OccurrencePair};
use std::collections::BTreeMap;

fn fixture(class: &str) -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    let maintained = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut entries = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    for name in ["trace_context", "span_context", "event_result"] {
        let module = format!("{name}.ncl");
        fs::copy(
            maintained.join(format!("catalogue/objects/extensions/{name}/main.ncl")),
            f.0.join("catalogue").join(&module),
        )?;
        entries["entries"]
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("entries".into()))?
            .push(
                json!({"id":format!("objects/{name}"),"kind":"extension_object","module":module}),
            );
    }
    fs::write(f.0.join("catalogue/manifest.ncl"), nickel(&entries)?)?;
    let mut schema = ecspect_core::evaluate(
        &maintained.join("catalogue/library/profiles/trace-context.ncl"),
        None,
    )?;
    schema["fields"]["event.ecspect.result.status_code"] = json!({"cardinality":"scalar"});
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(
            &json!({"name":"trace","classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},"schema":schema}),
        )?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({"record":"unclassified","schema":schema}))?,
    )?;
    let (uid, last) = if class == "api_activity" {
        (6003, 4)
    } else {
        (4002, 40)
    };
    spec["source"]["class"] = json!(class);
    spec["source"]["class_uid"] = json!(uid);
    spec["routes"] = json!([
        {"source_activities":(1..=last).collect::<Vec<_>>(),"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":["profiles/flags"]}},
        {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}
    ]);
    spec["rules"] = json!([{
        "operation":"object_string","association_id":"span_code","source_field":"trace","source_descend":["span"],
        "source_object":"span","source_value_field":"status_code","target_path":"span.ecspect.context.status_code","target_object":"objects/span_context",
        "witnesses":[{"source_depth":0,"source_field":"uid","target_depth":1,"target_field":"id"}],
        "reference_witnesses":[{"source_depth":1,"source_field":"uid","target_depth":0,"target_field":"trace_ref","referenced_owner":"trace","referenced_field":"id"}],
        "meaning":"Partial span code fixture: exact span UID and independently referenced trace UID; no inferred outcome."
    }]);
    Ok((f, spec))
}
fn raw(uid: u64, activity: u64) -> Value {
    json!({"class_uid":uid,"activity_id":activity,"trace":{"uid":"trace-a","span":{"uid":"span-a","start_time":1,"end_time":2,"status_code":"00403"}}})
}
fn ctx(activity: u64) -> Value {
    let mut c = context(if matches!(activity, 0 | 99) {
        activity
    } else {
        1
    });
    c["exact_context_number"] = json!(9007199254740993u64);
    c["trace"] = json!([
        {"id":"trace-a","ecspect":{"context":{"id_ref":"/trace/0/id"}}},
        {"id":"trace-b","ecspect":{"context":{"id_ref":"/trace/1/id"}}}
    ]);
    c["span"] = json!([{"id":"span-a","ecspect":{"context":{"id_ref":"/span/0/id","trace_ref":"/trace/0","start_time":1,"end_time":2}}}]);
    c
}
fn associations(raw: &[u8], context: &[u8]) -> BTreeMap<String, AssociationDeclaration> {
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    BTreeMap::from([(
        "span_code".into(),
        AssociationDeclaration {
            source_sha256: hash(raw),
            context_sha256: hash(context),
            pairs: vec![OccurrencePair {
                source: "/trace/span".into(),
                target: "/span/0/ecspect/context".into(),
            }],
        },
    )])
}
fn accepted(p: &ConversionPlan, raw: &Value, context: &Value) -> Result<String, Error> {
    let raw = serde_json::to_vec(raw)?;
    let context = serde_json::to_vec(context)?;
    let r = p.project_with_associations(&raw, &context, &associations(&raw, &context))?;
    assert_eq!(r.original, raw);
    assert_eq!(r.context, context);
    assert!(!r.report.complete_source_conversion);
    r.candidate
        .ok_or_else(|| Error::Invalid(format!("expected projection: {:?}", r.report)))
}
fn refused(p: &ConversionPlan, raw: &Value, context: &Value) -> Result<(), Error> {
    let raw = serde_json::to_vec(raw)?;
    let context = serde_json::to_vec(context)?;
    let r = p.project_with_associations(&raw, &context, &associations(&raw, &context))?;
    assert!(
        r.candidate.is_none(),
        "unexpected candidate: {:?}",
        r.report
    );
    assert!(r.report.candidate_sha256.is_none());
    assert_eq!(r.original, raw);
    assert_eq!(r.context, context);
    Ok(())
}
#[test]
fn span_code_preserves_exact_text_after_explicit_span_and_trace_association() -> Result<(), Error> {
    for (class, uid) in [("api_activity", 6003), ("http_activity", 4002)] {
        let (f, spec) = fixture(class)?;
        let p = f.compile(&spec)?;
        for activity in [0, 1, 2, 99] {
            for code in ["", "00403", "0x18", "réussi ✓", " 0 "] {
                let mut raw = raw(uid, activity);
                raw["trace"]["span"]["status_code"] = json!(code);
                let base = ctx(activity);
                let candidate = accepted(&p, &raw, &base)?;
                let mut expected = base.clone();
                expected["span"][0]["ecspect"]["context"]["status_code"] = json!(code);
                assert_eq!(serde_json::from_str::<Value>(&candidate)?, expected);
                assert_eq!(accepted(&p, &raw, &expected)?, candidate);
                assert!(expected["event"].get("outcome").is_none());
            }
        }
    }
    Ok(())
}
#[test]
fn matching_span_uid_does_not_authorize_a_foreign_trace_reference() -> Result<(), Error> {
    let (f, spec) = fixture("api_activity")?;
    let p = f.compile(&spec)?;
    let source = raw(6003, 1);
    let base = ctx(1);
    accepted(&p, &source, &base)?;
    for reference in [
        json!("/trace/1"),
        json!("/trace/00"),
        json!("/trace/0/id"),
        json!("/foreign"),
        json!("trace/0"),
        json!("/trace/9"),
        Value::Null,
        json!(["/trace/0"]),
    ] {
        let mut c = base.clone();
        c["foreign"] = c["trace"][0].clone();
        c["span"][0]["ecspect"]["context"]["trace_ref"] = reference;
        refused(&p, &source, &c)?;
    }
    let mut duplicate = base.clone();
    duplicate["trace"][1]["id"] = json!("trace-a");
    refused(&p, &source, &duplicate)?;
    Ok(())
}
#[test]
fn span_associations_are_exhaustive_and_bound_to_exact_documents() -> Result<(), Error> {
    let (f, spec) = fixture("api_activity")?;
    let p = f.compile(&spec)?;
    let source = serde_json::to_vec(&raw(6003, 1))?;
    let base = serde_json::to_vec(&ctx(1))?;
    let original = associations(&source, &base);
    assert!(p.project(&source, &base)?.candidate.is_none());
    for (source, base) in [
        (source.clone(), [base.as_slice(), b" "].concat()),
        ([source.as_slice(), b" "].concat(), base.clone()),
    ] {
        assert!(
            p.project_with_associations(&source, &base, &original)?
                .candidate
                .is_none()
        );
    }
    for (s, t) in [
        ("/trace/span", "/span/00/ecspect/context"),
        ("/trace/span/status_code", "/span/0/ecspect/context"),
        ("/trace/span", "/trace/0"),
    ] {
        let mut d = original.clone();
        d.get_mut("span_code")
            .ok_or_else(|| Error::Invalid("association".into()))?
            .pairs[0] = OccurrencePair {
            source: s.into(),
            target: t.into(),
        };
        assert!(
            p.project_with_associations(&source, &base, &d)?
                .candidate
                .is_none()
        );
    }
    let mut c = ctx(1);
    let mut extra = c["span"][0].clone();
    extra["ecspect"]["context"]["id_ref"] = json!("/span/1/id");
    extra["ecspect"]["context"]["trace_ref"] = json!("/trace/1");
    c["span"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("span array".into()))?
        .push(extra);
    refused(&p, &raw(6003, 1), &c)?;
    Ok(())
}
#[test]
fn span_projection_requires_source_identity_and_times_without_inventing_them() -> Result<(), Error>
{
    let (f, spec) = fixture("api_activity")?;
    let p = f.compile(&spec)?;
    let base = ctx(1);
    accepted(&p, &raw(6003, 1), &base)?;
    for (owner, field) in [
        ("trace", "uid"),
        ("span", "uid"),
        ("span", "start_time"),
        ("span", "end_time"),
    ] {
        for value in [None, Some(Value::Null), Some(json!([])), Some(json!(true))] {
            let mut source = raw(6003, 1);
            let object = if owner == "trace" {
                &mut source["trace"]
            } else {
                &mut source["trace"]["span"]
            };
            if let Some(value) = value {
                object[field] = value;
            } else {
                object
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("source owner".into()))?
                    .remove(field);
            }
            refused(&p, &source, &base)?;
        }
    }
    for (owner, field, value) in [
        ("trace", "uid", json!("")),
        ("span", "uid", json!("")),
        ("span", "start_time", json!(1.5)),
        ("span", "end_time", json!("2")),
    ] {
        let mut source = raw(6003, 1);
        if owner == "trace" {
            source["trace"][field] = value;
        } else {
            source["trace"]["span"][field] = value;
        }
        refused(&p, &source, &base)?;
    }
    for value in [Value::Null, json!(0), json!(true), json!([]), json!({})] {
        let mut source = raw(6003, 1);
        source["trace"]["span"]["status_code"] = value;
        refused(&p, &source, &base)?;
    }
    let mut source = raw(6003, 1);
    source["trace"]["span"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("span".into()))?
        .remove("status_code");
    assert_eq!(
        serde_json::from_str::<Value>(&accepted(&p, &source, &base)?)?,
        base
    );
    let mut c = base.clone();
    c["span"][0]["ecspect"]["context"]["status_code"] = json!("00403");
    refused(&p, &source, &c)?;
    Ok(())
}
#[test]
fn span_admission_checks_reference_paths_and_independent_text_witnesses() -> Result<(), Error> {
    let (f, spec) = fixture("api_activity")?;
    f.compile(&spec)?;
    for (field, value) in [
        ("source_depth", json!(8)),
        ("source_field", json!("start_time")),
        ("target_depth", json!(8)),
        ("target_field", json!("status_code")),
        ("referenced_owner", json!("span.ecspect.context")),
        ("referenced_field", json!("missing")),
    ] {
        let mut invalid = spec.clone();
        invalid["rules"][0]["reference_witnesses"][0][field] = value;
        assert!(f.compile(&invalid).is_err(), "reference field {field}");
    }
    for value in [
        json!([]),
        json!(vec![spec["rules"][0]["reference_witnesses"][0].clone(); 33]),
    ] {
        let mut invalid = spec.clone();
        invalid["rules"][0]["reference_witnesses"] = value;
        assert!(f.compile(&invalid).is_err());
    }
    let mut invalid = spec.clone();
    invalid["rules"][0]["source_value_field"] = json!("start_time");
    assert!(f.compile(&invalid).is_err());
    let mut invalid = spec.clone();
    invalid["rules"][0]["witnesses"][0]["target_depth"] = json!(0);
    invalid["rules"][0]["witnesses"][0]["target_field"] = json!("status_code");
    assert!(f.compile(&invalid).is_err());
    Ok(())
}

#[test]
fn late_span_conflict_discards_an_earlier_scalar_code_projection() -> Result<(), Error> {
    let (f, mut spec) = fixture("api_activity")?;
    spec["rules"].as_array_mut().ok_or_else(|| Error::Invalid("rules".into()))?.insert(0,json!({
        "operation":"identity_string","source_field":"status_code","target_path":"event.ecspect.result.status_code","target_object":"objects/event_result","meaning":"Independent class-level code fixture; no error or outcome inference."
    }));
    let p = f.compile(&spec)?;
    let mut source = raw(6003, 1);
    source["status_code"] = json!("class-code");
    let base = ctx(1);
    let result: Value = serde_json::from_str(&accepted(&p, &source, &base)?)?;
    assert_eq!(
        result["event"]["ecspect"]["result"]["status_code"],
        "class-code"
    );
    assert_eq!(
        result["span"][0]["ecspect"]["context"]["status_code"],
        "00403"
    );
    let mut conflict = base;
    conflict["span"][0]["ecspect"]["context"]["status_code"] = json!("different");
    refused(&p, &source, &conflict)?;
    Ok(())
}

#[test]
fn optional_trace_absence_never_waives_required_present_owner_identity() -> Result<(), Error> {
    let (f, spec) = fixture("api_activity")?;
    let p = f.compile(&spec)?;
    let mut base = ctx(1);
    base.as_object_mut()
        .ok_or_else(|| Error::Invalid("context".into()))?
        .remove("trace");
    base.as_object_mut()
        .ok_or_else(|| Error::Invalid("context".into()))?
        .remove("span");
    let input = json!({"class_uid":6003,"activity_id":1});
    let raw = serde_json::to_vec(&input)?;
    let context = serde_json::to_vec(&base)?;
    let mut d = associations(&raw, &context);
    d.get_mut("span_code")
        .ok_or_else(|| Error::Invalid("association".into()))?
        .pairs
        .clear();
    let r = p.project_with_associations(&raw, &context, &d)?;
    assert_eq!(
        r.candidate.as_deref(),
        Some(std::str::from_utf8(&context).map_err(|e| Error::Invalid(e.to_string()))?)
    );
    for trace in [
        Value::Null,
        json!([]),
        json!({}),
        json!({"uid":null}),
        json!({"uid":""}),
        json!({"uid":"trace-a","span":null}),
        json!({"uid":"trace-a","span":[]}),
    ] {
        let mut source = input.clone();
        source["trace"] = trace;
        let raw = serde_json::to_vec(&source)?;
        let mut d = associations(&raw, &context);
        d.get_mut("span_code")
            .ok_or_else(|| Error::Invalid("association".into()))?
            .pairs
            .clear();
        let r = p.project_with_associations(&raw, &context, &d)?;
        assert!(r.candidate.is_none(), "present malformed owner: {source}");
    }
    Ok(())
}

#[test]
fn reference_evidence_follows_the_selected_pointer_after_trace_permutation() -> Result<(), Error> {
    let (f, spec) = fixture("api_activity")?;
    let p = f.compile(&spec)?;
    let raw = serde_json::to_vec(&raw(6003, 1))?;
    for index in [0, 1] {
        let mut context = ctx(1);
        if index == 1 {
            context["trace"]
                .as_array_mut()
                .ok_or_else(|| Error::Invalid("traces".into()))?
                .swap(0, 1);
            for i in [0, 1] {
                context["trace"][i]["ecspect"]["context"]["id_ref"] =
                    json!(format!("/trace/{i}/id"));
            }
            context["span"][0]["ecspect"]["context"]["trace_ref"] = json!("/trace/1");
        }
        let bytes = serde_json::to_vec(&context)?;
        let result = p.project_with_associations(&raw, &bytes, &associations(&raw, &bytes))?;
        assert!(result.candidate.is_some(), "{:?}", result.report);
        let report = serde_json::to_value(&result.report)?;
        assert_eq!(
            report["object_associations"][0]["verification"]["references"],
            json!([{
                "source":"/trace/uid","reference":"/span/0/ecspect/context/trace_ref","target":format!("/trace/{index}/id")
            }])
        );
        assert_eq!(result.original, raw);
        assert_eq!(result.context, bytes);
    }
    Ok(())
}
