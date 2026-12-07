//! Portable mechanics regression; synthetic routes do not admit catalogue mappings.
use super::*;
use ecspect_core::conversion::{AssociationDeclaration, OccurrencePair};
use std::collections::BTreeMap;

fn fixture(enriched: bool) -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let declaration = f.0.join("reference.ncl");
    fs::write(
        &declaration,
        if enriched {
            include_str!("fixtures/osint-enriched-reference.ncl")
        } else {
            include_str!("fixtures/osint-reference.ncl")
        },
    )?;
    let mut spec = ecspect_core::evaluate(&declaration, None)?;
    spec["routes"] = json!([
        {"source_activities":[1,2],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":[]}},
        {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}
    ]);
    let owner = spec["rules"][0]["target_object"]
        .as_str()
        .ok_or_else(|| Error::Invalid("reference owner".into()))?;
    let prefix = if enriched {
        "threat.enrichments.indicator"
    } else {
        "threat.indicator"
    };
    let mut manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    manifest["entries"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("entries".into()))?
        .push(json!({"id":owner,"kind":"extension_object","module":"indicator.ncl"}));
    fs::write(f.0.join("catalogue/manifest.ncl"), nickel(&manifest)?)?;
    fs::write(
        f.0.join("catalogue/indicator.ncl"),
        nickel(&json!({
            "name":"fixture_indicator","instantiated_as":if enriched {"matched_indicator"} else {"indicator"},"roles":["target"],
            "ecs_fields":{"target":[format!("{prefix}.name"),format!("{prefix}.reference")]},"fields":[]
        }))?,
    )?;
    let indicator = json!({"cardinality":if enriched {"scalar_or_array"} else {"array"},"fields":{
        "name":{"cardinality":"scalar","required":true},"reference":{"cardinality":"array"}
    }});
    let fields = if enriched {
        json!({"threat.enrichments":{"cardinality":"array","fields":{"indicator":indicator}}})
    } else {
        json!({"threat.indicator":indicator})
    };
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({
            "record":"unclassified","schema":{"format_version":1,"fields":fields}
        }))?,
    )?;
    let mut auth = ecspect_core::evaluate(&f.0.join("catalogue/auth.ncl"), None)?;
    let target_fields = auth["schema"]["fields"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("auth fields".into()))?;
    for (key, value) in fields
        .as_object()
        .ok_or_else(|| Error::Invalid("indicator fields".into()))?
    {
        target_fields.insert(key.clone(), value.clone());
    }
    fs::write(f.0.join("catalogue/auth.ncl"), nickel(&auth)?)?;
    Ok((f, spec))
}
fn pointers(enriched: bool) -> [&'static str; 2] {
    if enriched {
        [
            "/threat/enrichments/1/indicator",
            "/threat/enrichments/0/indicator",
        ]
    } else {
        ["/threat/indicator/1", "/threat/indicator/0"]
    }
}
fn associations(
    raw: &[u8],
    context: &[u8],
    enriched: bool,
) -> BTreeMap<String, AssociationDeclaration> {
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    BTreeMap::from([(
        "osint_reference".into(),
        AssociationDeclaration {
            source_sha256: hash(raw),
            context_sha256: hash(context),
            pairs: pointers(enriched)
                .iter()
                .enumerate()
                .map(|(i, target)| OccurrencePair {
                    source: format!("/osint/{i}"),
                    target: (*target).into(),
                })
                .collect(),
        },
    )])
}
fn supplied(activity: u64, enriched: bool) -> Result<Vec<u8>, Error> {
    let mut value = json!({"user":{"name":"fixture"},"service":{"name":"fixture"}});
    if matches!(activity, 1 | 2) {
        value["ecspect"] = json!({"class":"authentication","activity":"logon"});
    }
    value["threat"] = if enriched {
        json!({"enrichments":[{"indicator":{"name":"second"}},{"indicator":{"name":"first"}}]})
    } else {
        json!({"indicator":[{"name":"second"},{"name":"first"}]})
    };
    let mut bytes = serde_json::to_vec(&value)?;
    if bytes.pop() != Some(b'}') {
        return Err(Error::Invalid("object context required".into()));
    }
    // Keep this token outside serde_json::Value: preparing a test must not round it.
    bytes.extend_from_slice(b",\"exact\":18446744073709551617}");
    Ok(bytes)
}
fn source(activity: u64) -> Result<Vec<u8>, Error> {
    Ok(serde_json::to_vec(
        &json!({"class_uid":5021,"activity_id":activity,"osint":[
            {"value":"first","src_url":"https://é.example/🦀?label=\"quoted\""},
            {"value":"second","src_url":"https://tip.example/report"}
        ]}),
    )?)
}
fn exercise(enriched: bool) -> Result<(), Error> {
    let (f, spec) = fixture(enriched)?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 99] {
        let raw = source(activity)?;
        let context = supplied(activity, enriched)?;
        let run = plan.project_with_associations(
            &raw,
            &context,
            &associations(&raw, &context, enriched),
        )?;
        let candidate = run
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("reference projection: {:?}", run.report)))?;
        assert_eq!(run.original, raw);
        assert_eq!(run.context, context);
        assert!(!run.report.complete_source_conversion);
        assert!(candidate.contains("18446744073709551617"));
        let mut expected: Value = serde_json::from_slice(&context)?;
        let source: Value = serde_json::from_slice(&raw)?;
        for (i, path) in pointers(enriched).iter().enumerate() {
            expected
                .pointer_mut(path)
                .ok_or_else(|| Error::Invalid("indicator".into()))?["reference"] =
                json!([source["osint"][i]["src_url"].clone()]);
        }
        assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
        let replay = plan.project_with_associations(
            &raw,
            candidate.as_bytes(),
            &associations(&raw, candidate.as_bytes(), enriched),
        )?;
        assert_eq!(replay.candidate.as_deref(), Some(candidate));
        // A late conflict must discard the earlier successful occurrence edit.
        let mut conflict: Value = serde_json::from_slice(&context)?;
        conflict
            .pointer_mut(pointers(enriched)[1])
            .ok_or_else(|| Error::Invalid("second".into()))?["reference"] = json!(["other"]);
        let conflict = serde_json::to_vec(&conflict)?;
        let refused = plan.project_with_associations(
            &raw,
            &conflict,
            &associations(&raw, &conflict, enriched),
        )?;
        assert!(refused.candidate.is_none());
        assert!(refused.report.candidate_sha256.is_none());
        assert_eq!(refused.original, raw);
        assert_eq!(refused.context, conflict);
        for bad in [Value::Null, json!(17), json!([]), json!({})] {
            let mut changed = source.clone();
            changed["osint"][1]["src_url"] = bad;
            let bytes = serde_json::to_vec(&changed)?;
            assert!(
                plan.project_with_associations(
                    &bytes,
                    &context,
                    &associations(&bytes, &context, enriched)
                )?
                .candidate
                .is_none()
            );
        }
        let mut missing = source.clone();
        missing["osint"][0]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("source object".into()))?
            .remove("src_url");
        let bytes = serde_json::to_vec(&missing)?;
        let absent = plan.project_with_associations(
            &bytes,
            &context,
            &associations(&bytes, &context, enriched),
        )?;
        let mut wanted = expected.clone();
        wanted
            .pointer_mut(pointers(enriched)[0])
            .and_then(Value::as_object_mut)
            .ok_or_else(|| Error::Invalid("target object".into()))?
            .remove("reference");
        assert_eq!(
            serde_json::from_str::<Value>(
                absent
                    .candidate
                    .as_deref()
                    .ok_or_else(|| Error::Invalid("optional text".into()))?
            )?,
            wanted
        );
        for mode in ["hash", "swap", "duplicate"] {
            let mut wrong = associations(&raw, &context, enriched);
            let assertion = wrong
                .get_mut("osint_reference")
                .ok_or_else(|| Error::Invalid("association".into()))?;
            match mode {
                "hash" => assertion.source_sha256 = "0".repeat(64),
                "swap" => {
                    let targets = pointers(enriched);
                    assertion.pairs[0].target = targets[1].into();
                    assertion.pairs[1].target = targets[0].into();
                }
                _ => assertion.pairs[1].source = assertion.pairs[0].source.clone(),
            }
            assert!(
                plan.project_with_associations(&raw, &context, &wrong)?
                    .candidate
                    .is_none()
            );
        }
    }
    Ok(())
}
#[test]
fn primary_text_reference_is_portable_and_atomic() -> Result<(), Error> {
    exercise(false)
}
#[test]
fn enriched_text_reference_is_portable_and_atomic() -> Result<(), Error> {
    exercise(true)
}

#[test]
fn text_reference_admission_keeps_encoding_witness_and_wrapper_guards() -> Result<(), Error> {
    for enriched in [false, true] {
        let (f, spec) = fixture(enriched)?;
        f.compile(&spec)?;
        for (key, value) in [
            ("target_encoding", json!("scalar")),
            ("witnesses", json!([])),
            ("source_value_field", json!("confidence_id")),
        ] {
            let mut bad = spec.clone();
            bad["rules"][0][key] = value;
            assert!(f.compile(&bad).is_err(), "accepted {key}");
        }
        if enriched {
            let mut bad = spec;
            bad["rules"][0]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("rule".into()))?
                .remove("target_wrapper_per_source");
            assert!(f.compile(&bad).is_err());
        }
    }
    Ok(())
}
