use super::*;
use ecspect_core::conversion::{AssociationDeclaration, OccurrencePair};
use std::collections::BTreeMap;

fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    let observation = json!({"cardinality":"array","fields":{
        "observed_value":{"cardinality":"scalar","required":true},
        "observation_count":{"cardinality":"scalar"},
        "observation_count_decimal":{"cardinality":"scalar"}
    }});
    let branch = json!({"cardinality":"array","fields":{
        "parameter_label":{"cardinality":"scalar","required":true},"observations":observation
    }});
    let fields = json!({"event.ecspect.anomaly_analysis":{"cardinality":"array","fields":{
        "anomalies":branch,"baselines":branch
    }}});
    let maintained = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut entries = vec![
        json!({"id":"events/auth","kind":"event","module":"auth.ncl"}),
        json!({"id":"events/session","kind":"event","module":"session.ncl"}),
        json!({"id":"profiles/flags","kind":"profile","module":"flags.ncl"}),
        json!({"id":"records/raw","kind":"record","module":"raw.ncl"}),
    ];
    for name in [
        "anomaly_analysis",
        "anomaly_pattern",
        "baseline_pattern",
        "anomaly_observation",
        "baseline_observation",
    ] {
        let id = if name == "anomaly_observation" {
            "objects/flags".to_owned()
        } else {
            format!("objects/{name}")
        };
        let module = format!("{name}.ncl");
        fs::copy(
            maintained.join(format!("catalogue/objects/extensions/{name}/main.ncl")),
            f.0.join("catalogue").join(&module),
        )?;
        entries.push(json!({"id":id,"kind":"extension_object","module":module}));
    }
    fs::remove_file(f.0.join("catalogue/object.ncl"))?;
    fs::write(
        f.0.join("catalogue/manifest.ncl"),
        nickel(&json!({"format_version":1,"ecs_version":"9.5.0","entries":entries}))?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(
            &json!({"name":"analyses","classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},"schema":{"format_version":1,"fields":fields}}),
        )?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(&json!({"record":"unclassified","schema":{"format_version":1,"fields":fields}}))?,
    )?;
    spec["source"]["class"] = json!("detection_finding");
    spec["source"]["class_uid"] = json!(2004);
    // Synthetic native selections isolate conversion mechanics; maintained finding
    // selections and their semantic qualification are tested separately.
    spec["routes"] = json!([
        {"source_activities":[1,2,3],"target":{"kind":"event","definition":"events/auth","activity":"logon","profiles":["profiles/flags"]}},
        {"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}
    ]);
    spec["rules"] = json!(["anomalies","baselines"].map(|name|json!({
        "operation":"object_nonnegative_integer","association_id":name,
        "source_field":"anomaly_analyses","source_descend":[name,"observations"],
        "source_object":"observation","source_value_field":"count",
        "target_path":format!("event.ecspect.anomaly_analysis.{name}.observations.observation_count"),
        "target_object":if name=="anomalies" {"objects/flags"} else {"objects/baseline_observation"},"forbidden_target_fields":["observation_count_decimal"],
        "witnesses":[{"source_depth":0,"source_field":"value","target_depth":0,"target_field":"observed_value"},{"source_depth":1,"source_field":"observation_parameter","target_depth":1,"target_field":"parameter_label"}],
        "meaning":"Occurrence count for the explicitly associated observation, with independent native context"
    })));
    Ok((f, spec))
}
fn raw(activity: u64) -> Value {
    json!({"class_uid":2004,"activity_id":activity,"anomaly_analyses":[
        {"anomalies":[{"observation_parameter":"agent","observations":[{"value":"curl","count":2},{"value":"curl","count":9007199254740993_u64},{"value":"python"}]}],"baselines":[{"observation_parameter":"agent","observations":[{"value":"curl","count":7}]}]},
        {"anomalies":[{"observation_parameter":"agent","observations":[{"value":"curl","count":0}]}],"baselines":[{"observation_parameter":"agent","observations":[{"value":"curl","count":11}]}]}
    ]})
}
fn ctx(activity: u64) -> Value {
    let mut c = context(if matches!(activity, 0 | 99) {
        activity
    } else {
        1
    });
    c["event"]["ecspect"]["anomaly_analysis"] = json!([
        {"anomalies":[{"parameter_label":"agent","observations":[{"observed_value":"curl"},{"observed_value":"curl"},{"observed_value":"python"}]}],"baselines":[{"parameter_label":"agent","observations":[{"observed_value":"curl"}]}]},
        {"anomalies":[{"parameter_label":"agent","observations":[{"observed_value":"curl"}]}],"baselines":[{"parameter_label":"agent","observations":[{"observed_value":"curl"}]}]}
    ]);
    c
}
fn declarations(raw: &[u8], ctx: &[u8]) -> BTreeMap<String, AssociationDeclaration> {
    let hash = |b: &[u8]| {
        Sha256::digest(b)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    [
        ("anomalies", vec![(0, 0), (0, 1), (0, 2), (1, 0)]),
        ("baselines", vec![(0, 0), (1, 0)]),
    ]
    .into_iter()
    .map(|(name, indices)| {
        (
            name.into(),
            AssociationDeclaration {
                source_sha256: hash(raw),
                context_sha256: hash(ctx),
                pairs: indices
                    .into_iter()
                    .map(|(a, o)| OccurrencePair {
                        source: format!("/anomaly_analyses/{a}/{name}/0/observations/{o}"),
                        target: format!(
                            "/event/ecspect/anomaly_analysis/{a}/{name}/0/observations/{o}"
                        ),
                    })
                    .collect(),
            },
        )
    })
    .collect()
}
#[test]
fn object_counts_use_explicit_occurrences_on_every_route_and_keep_partial_inventory()
-> Result<(), Error> {
    let (f, spec) = fixture()?;
    let p = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 99] {
        let raw = serde_json::to_vec(&raw(activity))?;
        let context = serde_json::to_vec(&ctx(activity))?;
        let d = declarations(&raw, &context);
        let r = p.project_with_associations(&raw, &context, &d)?;
        let candidate = r
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("{:?}", r.report)))?;
        let mut expected = ctx(activity);
        for (a, branch, o, count) in [
            (0, "anomalies", 0, 2),
            (0, "anomalies", 1, 9007199254740993_u64),
            (1, "anomalies", 0, 0),
            (0, "baselines", 0, 7),
            (1, "baselines", 0, 11),
        ] {
            expected["event"]["ecspect"]["anomaly_analysis"][a][branch][0]["observations"][o]["observation_count"] =
                json!(count);
        }
        assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
        assert!(
            r.report
                .unconverted_source_attributes
                .iter()
                .any(|s| s == "anomaly_analyses")
        );
        assert!(!r.report.complete_source_conversion);
        assert_eq!(r.original, raw);
        assert_eq!(r.context, context);
        let report = serde_json::to_value(&r.report)?;
        assert_eq!(
            report["object_associations"].as_array().map(Vec::len),
            Some(2)
        );
        assert_eq!(
            report["object_occurrences"].as_array().map(Vec::len),
            Some(6)
        );
        assert!(p.project(&raw, &context)?.candidate.is_none());
    }
    Ok(())
}
#[test]
fn object_counts_refuse_late_conflicts_stale_and_cross_rule_associations_atomically()
-> Result<(), Error> {
    let (f, spec) = fixture()?;
    let p = f.compile(&spec)?;
    let source = serde_json::to_vec(&raw(1))?;
    let context = serde_json::to_vec(&ctx(1))?;
    let canonical = declarations(&source, &context);
    let mut crossed = canonical.clone();
    // Both rule-local associations are exhaustive and preserve parents; together
    // they disagree about which analysis owns their observations.
    crossed
        .get_mut("baselines")
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .pairs
        .swap(0, 1);
    let pairs = &mut crossed
        .get_mut("baselines")
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .pairs;
    let left = pairs[0].target.clone();
    pairs[0].target = pairs[1].target.clone();
    pairs[1].target = left;
    let mut missing = canonical.clone();
    missing.remove("baselines");
    let mut extra = canonical.clone();
    extra.insert("unmanaged".into(), canonical["baselines"].clone());
    let mut stale = canonical.clone();
    stale
        .get_mut("anomalies")
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .context_sha256 = "0".repeat(64);
    let mut over_count = canonical.clone();
    let declaration = over_count
        .get_mut("anomalies")
        .ok_or_else(|| Error::Invalid("fixture".into()))?;
    declaration.pairs = vec![declaration.pairs[0].clone(); 4097];
    let mut over_bytes = canonical.clone();
    over_bytes
        .get_mut("anomalies")
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .pairs[0]
        .source = "/".repeat(1024 * 1024 + 1);
    for d in [crossed, missing, extra, stale, over_count, over_bytes] {
        let result = p.project_with_associations(&source, &context, &d)?;
        assert!(result.candidate.is_none());
        assert_eq!(serde_json::to_value(result.report.refusal)?, "association");
        assert_eq!(result.original, source);
        assert_eq!(result.context, context);
    }
    for (field, value, reason) in [
        ("observation_count", json!(12), "target_conflict"),
        ("observation_count_decimal", json!("11"), "target_conflict"),
    ] {
        let mut c = ctx(1);
        c["event"]["ecspect"]["anomaly_analysis"][1]["baselines"][0]["observations"][0][field] =
            value;
        let bytes = serde_json::to_vec(&c)?;
        let result =
            p.project_with_associations(&source, &bytes, &declarations(&source, &bytes))?;
        assert!(result.candidate.is_none());
        assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
    }
    let mut c = ctx(1);
    c.as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .remove("user");
    let bytes = serde_json::to_vec(&c)?;
    let result = p.project_with_associations(&source, &bytes, &declarations(&source, &bytes))?;
    assert!(result.candidate.is_none());
    assert_eq!(
        serde_json::to_value(result.report.refusal)?,
        "target_invalid"
    );
    Ok(())
}
#[test]
fn object_count_domains_and_existing_tokens_are_exact() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let p = f.compile(&spec)?;
    let c = serde_json::to_vec(&ctx(1))?;
    for token in [
        "null",
        "true",
        "\"1\"",
        "[]",
        "{}",
        "-1",
        "0.5",
        "1.00000000000000001",
        "9223372036854775808",
        "1e400",
    ] {
        let s =
            serde_json::to_string(&raw(1))?.replace("\"count\":11", &format!("\"count\":{token}"));
        let r = p.project_with_associations(s.as_bytes(), &c, &declarations(s.as_bytes(), &c))?;
        assert!(r.candidate.is_none(), "{token}");
        assert_eq!(
            serde_json::to_value(r.report.refusal)?,
            "source_value",
            "{token}"
        );
    }
    for token in ["-0", "1e3", "1000.00", "9223372036854775807"] {
        let s =
            serde_json::to_string(&raw(1))?.replace("\"count\":11", &format!("\"count\":{token}"));
        let r = p.project_with_associations(s.as_bytes(), &c, &declarations(s.as_bytes(), &c))?;
        assert!(
            r.candidate
                .as_ref()
                .is_some_and(|v| v.contains(&format!("\"observation_count\":{token}")))
        );
    }
    let mut c = ctx(1);
    c["event"]["ecspect"]["anomaly_analysis"][1]["baselines"][0]["observations"][0]["observation_count"] =
        json!(11);
    let c = serde_json::to_string(&c)?
        .replace("\"observation_count\":11", "\"observation_count\":11.00");
    let s = serde_json::to_vec(&raw(1))?;
    let r = p.project_with_associations(&s, c.as_bytes(), &declarations(&s, c.as_bytes()))?;
    assert!(
        r.candidate
            .as_ref()
            .is_some_and(|v| v.contains("\"observation_count\":11.00"))
    );
    Ok(())
}

#[test]
fn object_count_admission_checks_source_owners_witnesses_and_all_route_leaf_shapes()
-> Result<(), Error> {
    let (f, spec) = fixture()?;
    f.compile(&spec)?;
    for (pointer, value) in [
        ("/rules/0/source_object", json!("baseline")),
        ("/rules/0/source_value_field", json!("value")),
        ("/rules/0/source_descend", json!(["anomalies", "missing"])),
        ("/rules/0/witnesses/0/source_field", json!("count")),
        ("/rules/0/witnesses/0/source_depth", json!(3)),
        (
            "/rules/0/witnesses/0/target_field",
            json!("observation_count"),
        ),
        ("/rules/0/forbidden_target_fields", json!(["missing"])),
        ("/rules/1/association_id", json!("anomalies")),
        (
            "/rules/1/source_descend",
            json!(["anomalies", "observations"]),
        ),
    ] {
        let mut bad = spec.clone();
        *bad.pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid("fixture pointer".into()))? = value;
        assert!(f.compile(&bad).is_err(), "{pointer}");
    }
    // Known routes still cover a scalar; the Unknown/Other route must do so too.
    let path = f.0.join("catalogue/raw.ncl");
    let value = Catalogue::load(&f.0)?.definition("records/raw")?;
    for shape in ["array", "scalar_or_array"] {
        let mut bad = value.clone();
        bad["schema"]["fields"]["event.ecspect.anomaly_analysis"]["fields"]["baselines"]["fields"]
            ["observations"]["fields"]["observation_count"]["cardinality"] = json!(shape);
        fs::write(&path, nickel(&bad)?)?;
        assert!(f.compile(&spec).is_err(), "{shape}");
    }
    Ok(())
}
#[test]
fn object_counts_honor_explicit_duplicate_permutations_and_refuse_source_less_values()
-> Result<(), Error> {
    let (f, spec) = fixture()?;
    let p = f.compile(&spec)?;
    let s = serde_json::to_vec(&raw(1))?;
    let c = serde_json::to_vec(&ctx(1))?;
    let mut d = declarations(&s, &c);
    let pairs = &mut d
        .get_mut("anomalies")
        .ok_or_else(|| Error::Invalid("fixture".into()))?
        .pairs;
    let old = pairs[0].target.clone();
    pairs[0].target = pairs[1].target.clone();
    pairs[1].target = old;
    let result = p.project_with_associations(&s, &c, &d)?;
    let candidate: Value = serde_json::from_str(
        result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?,
    )?;
    assert_eq!(
        candidate["event"]["ecspect"]["anomaly_analysis"][0]["anomalies"][0]["observations"][0]["observation_count"],
        9007199254740993_u64
    );
    assert_eq!(
        candidate["event"]["ecspect"]["anomaly_analysis"][0]["anomalies"][0]["observations"][1]["observation_count"],
        2
    );
    let mut c = ctx(1);
    c["event"]["ecspect"]["anomaly_analysis"][0]["anomalies"][0]["observations"][2]["observation_count"] =
        json!(0);
    let c = serde_json::to_vec(&c)?;
    let r = p.project_with_associations(&s, &c, &declarations(&s, &c))?;
    assert!(r.candidate.is_none());
    assert_eq!(
        serde_json::to_value(r.report.refusal)?,
        "target_without_source"
    );
    Ok(())
}

#[test]
fn scalar_and_object_rules_share_one_atomic_publication_gate() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    let catalogue = Catalogue::load(&f.0)?;
    for id in ["profiles/flags", "records/raw"] {
        let mut definition = catalogue.definition(id)?;
        definition["schema"]["fields"]["event.ecspect.aggregation.count"] =
            json!({"cardinality":"scalar","minimum":0});
        let file = if id == "profiles/flags" {
            "flags.ncl"
        } else {
            "raw.ncl"
        };
        fs::write(f.0.join("catalogue").join(file), nickel(&definition)?)?;
    }
    let manifest_path = f.0.join("catalogue/manifest.ncl");
    // Append one explicit owner entry to the standalone fixture manifest.
    let manifest = fs::read_to_string(&manifest_path)?;
    let entry = "{\"id\"=\"objects/aggregation\",\"kind\"=\"extension_object\",\"module\"=\"aggregation.ncl\"},";
    fs::write(
        &manifest_path,
        manifest.replacen("\"entries\"=[", &format!("\"entries\"=[{entry}"), 1),
    )?;
    fs::write(
        f.0.join("catalogue/aggregation.ncl"),
        nickel(
            &json!({"name":"event_aggregation","instantiated_as":"aggregation","roles":["target"],"fields":[{"path":"event.ecspect.aggregation.count","type":"long"}]}),
        )?,
    )?;
    spec["rules"].as_array_mut().ok_or_else(||Error::Invalid("fixture rules".into()))?.insert(1,json!({"operation":"identity_nonnegative_integer","source_field":"count","target_object":"objects/aggregation","target_path":"event.ecspect.aggregation.count","meaning":"Source reported aggregate count, independent of observation counts"}));
    let plan = f.compile(&spec)?;
    let mut s = raw(1);
    s["count"] = json!(42);
    let s = serde_json::to_vec(&s)?;
    let c = serde_json::to_vec(&ctx(1))?;
    let result = plan.project_with_associations(&s, &c, &declarations(&s, &c))?;
    let candidate: Value = serde_json::from_str(
        result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("{:?}", result.report)))?,
    )?;
    assert_eq!(candidate["event"]["ecspect"]["aggregation"]["count"], 42);
    assert_eq!(
        candidate["event"]["ecspect"]["anomaly_analysis"][1]["baselines"][0]["observations"][0]["observation_count"],
        11
    );
    assert_eq!(result.report.rules.len(), 3);
    assert_eq!(result.report.rules[1].rule.source_field(), "count");
    let mut c = ctx(1);
    c["event"]["ecspect"]["anomaly_analysis"][1]["baselines"][0]["observations"][0]["observation_count"] =
        json!(12);
    let c = serde_json::to_vec(&c)?;
    let refused = plan.project_with_associations(&s, &c, &declarations(&s, &c))?;
    assert!(refused.candidate.is_none());
    assert_eq!(
        serde_json::to_value(refused.report.refusal)?,
        "target_conflict"
    );
    assert_eq!(refused.original, s);
    assert_eq!(refused.context, c);
    Ok(())
}
