use super::*;
use ecspect_core::conversion::{AssociationDeclaration, OccurrencePair};
use std::{collections::BTreeMap, time::Instant};

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    // A retained fixture makes this regression independent of migration scratch.
    let declaration = f.0.join("confidence.ncl");
    fs::write(
        &declaration,
        include_str!("fixtures/osint-confidence-primary.ncl"),
    )?;
    let mut spec = ecspect_core::evaluate(&declaration, None)?;
    spec["routes"] = json!([{"source_activities":[1,2],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":[]}},{"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}]);
    spec["rules"][0]["target_object"] = json!("objects/indicator_source");
    let owners = [
        json!({"path":"threat.indicator.ecspect.indicator_source.confidence_label","type":"keyword"}),
        json!({"path":"threat.indicator.ecspect.indicator_source.confidence_unmapped_code","type":"long"}),
    ];
    let mut manifest = ecspect_core::evaluate(&f.0.join("catalogue/manifest.ncl"), None)?;
    manifest["entries"].as_array_mut().ok_or_else(||Error::Invalid("manifest entries".into()))?.push(json!({"id":"objects/indicator_source","kind":"extension_object","module":"indicator.ncl"}));
    manifest["entries"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("manifest entries".into()))?
        .push(json!({"id":"objects/score","kind":"extension_object","module":"score.ncl"}));
    fs::write(
        f.0.join("catalogue/score.ncl"),
        nickel(
            &json!({"name":"indicator_score","instantiated_as":"indicator_score","roles":["target"],"fields":[
                {"path":"event.ecspect.indicator_score.score","type":"long"},
                {"path":"event.ecspect.indicator_score.observed_value","type":"keyword"}
            ]}),
        )?,
    )?;
    fs::write(f.0.join("catalogue/manifest.ncl"), nickel(&manifest)?)?;
    fs::write(
        f.0.join("catalogue/indicator.ncl"),
        nickel(
            &json!({"name":"indicator_source_metadata","instantiated_as":"indicator_source","roles":["target"],"fields":owners}),
        )?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(
            &json!({"record":"unclassified","schema":{"format_version":1,"fields":{"threat.indicator":{"cardinality":"array","fields":{
                "name":{"cardinality":"scalar","required":true},
                "confidence":{"cardinality":"scalar"},
                "ecspect.indicator_source.confidence_label":{"cardinality":"scalar"},
                "ecspect.indicator_source.confidence_unmapped_code":{"cardinality":"scalar"}
            }}}}}),
        )?,
    )?;
    let mut raw_definition = ecspect_core::evaluate(&f.0.join("catalogue/raw.ncl"), None)?;
    raw_definition["schema"]["fields"]["event.ecspect.indicator_score"] = json!({"cardinality":"array","fields":{"observed_value":{"cardinality":"scalar","required":true},"score":{"cardinality":"scalar"}}});
    fs::write(f.0.join("catalogue/raw.ncl"), nickel(&raw_definition)?)?;
    let mut auth = ecspect_core::evaluate(&f.0.join("catalogue/auth.ncl"), None)?;
    auth["schema"]["fields"]["threat.indicator"] =
        raw_definition["schema"]["fields"]["threat.indicator"].clone();
    auth["schema"]["fields"]["event.ecspect.indicator_score"] =
        raw_definition["schema"]["fields"]["event.ecspect.indicator_score"].clone();
    fs::write(f.0.join("catalogue/auth.ncl"), nickel(&auth)?)?;
    spec["rules"].as_array_mut().ok_or_else(||Error::Invalid("rules missing".into()))?.push(json!({
        "operation":"object_nonnegative_integer","association_id":"test_score",
        "source_field":"osint","source_descend":[],"source_object":"osint","source_value_field":"risk_score",
        "target_path":"event.ecspect.indicator_score.score","target_object":"objects/score",
        "forbidden_target_fields":[],"witnesses":[{"source_depth":0,"source_field":"value","target_depth":0,"target_field":"observed_value"}],
        "meaning":"Synthetic nonnegative fixture for mixed-stage mechanics; no semantic catalogue binding or complete score conversion is admitted."
    }));
    Ok((f, spec))
}
fn pairs(raw: &[u8], context: &[u8], ids: &[&str]) -> BTreeMap<String, AssociationDeclaration> {
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    ids.iter()
        .map(|id| {
            (
                String::from(*id),
                AssociationDeclaration {
                    source_sha256: hash(raw),
                    context_sha256: hash(context),
                    pairs: vec![
                        OccurrencePair {
                            source: "/osint/0".into(),
                            target: if *id == "test_score" {
                                "/event/ecspect/indicator_score/1"
                            } else {
                                "/threat/indicator/1"
                            }
                            .into(),
                        },
                        OccurrencePair {
                            source: "/osint/1".into(),
                            target: if *id == "test_score" {
                                "/event/ecspect/indicator_score/0"
                            } else {
                                "/threat/indicator/0"
                            }
                            .into(),
                        },
                    ],
                },
            )
        })
        .collect()
}

#[test]
fn mixed_stages_preserve_exact_values_rule_order_replay_and_atomic_refusal() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let catalogue = Catalogue::load(&f.0)?;
    let mut observations = Vec::new();
    for mode in ["mixed", "reversed", "enumeration", "integer"] {
        let mut declaration = spec.clone();
        let rules = declaration["rules"]
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("rules missing".into()))?;
        match mode {
            "reversed" => rules.reverse(),
            "enumeration" => {
                rules.pop();
            }
            "integer" => {
                rules.remove(0);
            }
            _ => (),
        }
        let owned_ids: Vec<_> = rules
            .iter()
            .filter_map(|r| r["association_id"].as_str().map(str::to_owned))
            .collect();
        let ids: Vec<_> = owned_ids.iter().map(String::as_str).collect();
        let plan = ConversionPlan::compile(&catalogue, nickel(&declaration)?.as_bytes())?;
        let raw = br#"{"class_uid":5021,"activity_id":0,"osint":[{"value":"first","confidence_id":1,"confidence":"Low","risk_score":9007199254740993},{"value":"second","confidence_id":990e-1,"confidence":"reported","risk_score":0e0}]}"#;
        let context = br#"{"threat":{"indicator":[{"name":"second"},{"name":"first"}]},"event":{"ecspect":{"indicator_score":[{"observed_value":"second"},{"observed_value":"first"}]}},"exact":18446744073709551617}"#;
        let associations = pairs(raw, context, &ids);
        let result = plan.project_with_associations(raw, context, &associations)?;
        let candidate = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("{mode}: {:?}", result.report)))?;
        assert!(candidate.contains("18446744073709551617"));
        let value: Value = serde_json::from_str(candidate)?;
        if mode != "integer" {
            assert_eq!(value["threat"]["indicator"][1]["confidence"], "Low");
            assert!(candidate.contains("\"confidence_unmapped_code\":990e-1"));
        }
        if mode != "enumeration" {
            assert_eq!(
                value["event"]["ecspect"]["indicator_score"][1]["score"],
                json!(9007199254740993_u64)
            );
            assert!(candidate.contains("\"score\":0e0"));
        }
        assert_eq!(result.original, raw);
        assert_eq!(result.context, context);
        let report = serde_json::to_value(&result.report)?;
        let reported: Vec<_> = report["rules"]
            .as_array()
            .ok_or_else(|| Error::Invalid("report rules".into()))?
            .iter()
            .map(|r| r["rule"]["association_id"].clone())
            .collect();
        assert_eq!(reported, ids.iter().map(|id| json!(id)).collect::<Vec<_>>());
        let replay = plan.project_with_associations(
            raw,
            candidate.as_bytes(),
            &pairs(raw, candidate.as_bytes(), &ids),
        )?;
        assert_eq!(replay.candidate.as_deref(), Some(candidate));
        let mut refusals = Vec::new();
        for field in ["confidence_id", "risk_score"] {
            if (mode == "integer" && field == "confidence_id")
                || (mode == "enumeration" && field == "risk_score")
            {
                continue;
            }
            let mut bad: Value = serde_json::from_slice(raw)?;
            bad["osint"][1][field] = json!(null);
            let bytes = serde_json::to_vec(&bad)?;
            let rejected =
                plan.project_with_associations(&bytes, context, &pairs(&bytes, context, &ids))?;
            assert!(rejected.candidate.is_none());
            assert!(rejected.report.candidate_sha256.is_none());
            assert_eq!(rejected.context, context);
            refusals.push(serde_json::to_value(&rejected.report)?);
        }
        let loops = 200;
        let start = Instant::now();
        for _ in 0..loops {
            let run = plan.project_with_associations(raw, context, &associations)?;
            assert_eq!(run.candidate.as_deref(), Some(candidate));
            std::hint::black_box(run);
        }
        observations.push(json!({"mode":mode,"candidate":candidate,"report":report,"replay":replay.report,"refusals":refusals,"loops":loops,"projection_ns":start.elapsed().as_nanos()}));
    }
    if let Ok(path) = env::var("ECSPECT_STAGE_REPORT") {
        fs::write(path, serde_json::to_vec_pretty(&observations)?)?;
    }
    Ok(())
}
