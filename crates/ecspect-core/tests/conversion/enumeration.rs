use super::*;

// Independent expected source captions/native values; never read the conversion declaration.
type KnownValue = (u64, &'static str, &'static str);
type Pair = (&'static str, &'static str, &'static [KnownValue]);
const PROTOCOL: &[KnownValue] = &[
    (1, "NTLM", "ntlm"),
    (2, "Kerberos", "kerberos"),
    (3, "Digest", "digest"),
    (4, "OpenID", "openid"),
    (5, "SAML", "saml"),
    (6, "OAUTH 2.0", "oauth2"),
    (7, "PAP", "pap"),
    (8, "CHAP", "chap"),
    (9, "EAP", "eap"),
    (10, "RADIUS", "radius"),
    (11, "Basic Authentication", "basic"),
    (12, "LDAP", "ldap"),
];
const LOGON: &[KnownValue] = &[
    (1, "System", "system"),
    (2, "Interactive", "interactive"),
    (3, "Network", "network"),
    (4, "Batch", "batch"),
    (5, "OS Service", "os_service"),
    (7, "Unlock", "unlock"),
    (8, "Network Cleartext", "network_cleartext"),
    (9, "New Credentials", "new_credentials"),
    (10, "Remote Interactive", "remote_interactive"),
    (11, "Cached Interactive", "cached_interactive"),
    (12, "Cached Remote Interactive", "cached_remote_interactive"),
    (13, "Cached Unlock", "cached_unlock"),
];
const SWITCH: &[KnownValue] = &[
    (1, "Substitute User", "substitute_user"),
    (2, "Impersonate", "impersonate"),
];
const PAIRS: &[Pair] = &[
    ("auth_protocol", "protocol", PROTOCOL),
    ("logon_type", "logon_type", LOGON),
    ("account_switch_type", "account_switch_type", SWITCH),
];
fn path(leaf: &str) -> String {
    format!("event.ecspect.authentication.{leaf}")
}
fn fixture() -> Result<(Fixture, Value), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    let mut fields = serde_json::Map::new();
    let mut owners = Vec::new();
    let mut rules = Vec::new();
    let mut exclusive = Vec::new();
    for (_, target) in FLAGS {
        fields.insert(path(target), json!({"cardinality":"scalar"}));
        owners.push(json!({"path":path(target),"type":"boolean"}));
    }
    for (source, target, values) in PAIRS {
        let label = path(&format!("{target}_label"));
        let unknown = path(&format!("unmapped_{target}_code"));
        let native = path(target);
        let allowed: Vec<_> = values.iter().map(|(_, _, v)| *v).collect();
        fields.insert(
            native.clone(),
            json!({"cardinality":"scalar","allowed_values":allowed}),
        );
        fields.insert(label.clone(), json!({"cardinality":"scalar"}));
        fields.insert(
            unknown.clone(),
            json!({"cardinality":"scalar","allowed_values":[0,99]}),
        );
        owners.extend([
            json!({"path":native,"type":"keyword","allowed_values":allowed}),
            json!({"path":label,"type":"keyword"}),
            json!({"path":unknown,"type":"long"}),
        ]);
        exclusive.push(json!([native, unknown]));
        rules.push(json!({"operation":"paired_enumeration","source_field":format!("{source}_id"),"source_label_field":source,"target_path":native,"target_label_path":label,"target_unmapped_path":unknown,"target_object":"objects/flags","meaning":"Observed source pair; known captions checked; no inferred principal or outcome","known_values":values.iter().map(|(id,_,v)|json!({"source_id":id,"target_value":v})).collect::<Vec<_>>()}));
    }
    spec["rules"] = json!(rules);
    fs::write(
        f.0.join("catalogue/object.ncl"),
        nickel(
            &json!({"name":"flags","instantiated_as":"authentication","roles":["target"],"fields":owners}),
        )?,
    )?;
    fs::write(
        f.0.join("catalogue/flags.ncl"),
        nickel(
            &json!({"name":"flags","classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},"schema":{"format_version":1,"fields":fields,"not_together":exclusive}}),
        )?,
    )?;
    fs::write(
        f.0.join("catalogue/raw.ncl"),
        nickel(
            &json!({"record":"unclassified","schema":{"format_version":1,"fields":fields,"not_together":exclusive}}),
        )?,
    )?;
    Ok((f, spec))
}
fn check(
    plan: &ConversionPlan,
    source: &Value,
    ctx: &Value,
    expected: &Value,
) -> Result<(), Error> {
    let raw = serde_json::to_vec(source)?;
    let base = serde_json::to_vec(ctx)?;
    let projected = plan.project(&raw, &base)?;
    let candidate = projected.candidate.as_ref().ok_or_else(|| {
        Error::Invalid(format!("unexpected enum refusal: {:?}", projected.report))
    })?;
    assert_eq!(serde_json::from_str::<Value>(candidate)?, *expected);
    assert_eq!(projected.original, raw);
    assert_eq!(projected.context, base);
    assert!(!projected.report.complete_source_conversion);
    assert!(projected.report.unconverted_source_attributes.is_empty());
    Ok(())
}
#[test]
fn enumeration_known_unknown_other_absence_and_labels_preserve_full_expected_candidates()
-> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let ctx = context(activity);
        check(
            &plan,
            &json!({"class_uid":3002,"activity_id":activity}),
            &ctx,
            &ctx,
        )?;
        for (source, target, values) in PAIRS {
            for (id, caption, native) in *values {
                for with_label in [false, true] {
                    let mut raw = json!({"class_uid":3002,"activity_id":activity});
                    raw[format!("{source}_id")] = json!(id);
                    let mut expected = ctx.clone();
                    expected["event"]["ecspect"]["authentication"][*target] = json!(native);
                    if with_label {
                        raw[*source] = json!(caption);
                        expected["event"]["ecspect"]["authentication"][format!("{target}_label")] =
                            json!(caption);
                    }
                    check(&plan, &raw, &ctx, &expected)?;
                    check(&plan, &raw, &expected, &expected)?;
                }
            }
            for (id, label) in [(0, "Unknown"), (99, "Vendor \"Other\" 雪")] {
                for with_label in [false, true] {
                    let mut raw = json!({"class_uid":3002,"activity_id":activity});
                    raw[format!("{source}_id")] = json!(id);
                    let mut expected = ctx.clone();
                    expected["event"]["ecspect"]["authentication"]
                        [format!("unmapped_{target}_code")] = json!(id);
                    if with_label {
                        raw[*source] = json!(label);
                        expected["event"]["ecspect"]["authentication"][format!("{target}_label")] =
                            json!(label);
                    }
                    check(&plan, &raw, &ctx, &expected)?;
                }
            }
            for label in ["", "custom source label", "Kerberos", "Unknown", "Other"] {
                let mut raw = json!({"class_uid":3002,"activity_id":activity});
                raw[*source] = json!(label);
                let mut expected = ctx.clone();
                expected["event"]["ecspect"]["authentication"][format!("{target}_label")] =
                    json!(label);
                check(&plan, &raw, &ctx, &expected)?;
            }
        }
    }
    Ok(())
}
#[test]
fn enumeration_bad_values_captions_and_target_branches_refuse_atomically() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let ctx = serde_json::to_vec(&context(1))?;
    for (field, _, _) in PAIRS {
        for invalid in [
            Value::Null,
            json!(true),
            json!("1"),
            json!(1.5),
            json!(-1),
            json!([]),
            json!({}),
            json!(100),
        ] {
            let mut raw = json!({"class_uid":3002,"activity_id":1,"auth_protocol_id":2});
            raw[format!("{field}_id")] = invalid;
            let bytes = serde_json::to_vec(&raw)?;
            let p = plan.project(&bytes, &ctx)?;
            assert!(p.candidate.is_none());
            assert!(p.report.candidate_sha256.is_none());
            assert_eq!(serde_json::to_value(p.report.refusal)?, "source_value");
        }
        for invalid in [Value::Null, json!(true), json!(1), json!([]), json!({})] {
            let mut raw = json!({"class_uid":3002,"activity_id":1});
            raw[*field] = invalid;
            assert!(
                plan.project(&serde_json::to_vec(&raw)?, &ctx)?
                    .candidate
                    .is_none()
            );
        }
        for id in [0, 1] {
            let mut raw = json!({"class_uid":3002,"activity_id":1});
            raw[format!("{field}_id")] = json!(id);
            raw[*field] = json!("incorrect caption");
            assert!(
                plan.project(&serde_json::to_vec(&raw)?, &ctx)?
                    .candidate
                    .is_none()
            );
        }
    }
    assert!(
        plan.project(
            br#"{"class_uid":3002,"activity_id":1,"logon_type_id":6}"#,
            &ctx
        )?
        .candidate
        .is_none()
    );
    let raw = br#"{"class_uid":3002,"activity_id":1,"auth_protocol_id":2}"#;
    for fields in [
        json!({"protocol":"ntlm"}),
        json!({"unmapped_protocol_code":99}),
        json!({"protocol_label":"Kerberos"}),
        json!({"logon_type":"interactive"}),
    ] {
        let mut base = context(1);
        base["event"]["ecspect"]["authentication"] = fields;
        assert!(
            plan.project(raw, &serde_json::to_vec(&base)?)?
                .candidate
                .is_none()
        );
    }
    Ok(())
}
#[test]
fn enumeration_exact_integer_spelling_and_untouched_numbers_are_preserved() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let plan = f.compile(&spec)?;
    let mut ctx = serde_json::to_string(&context(1))?;
    ctx.pop();
    ctx.push_str(",\"exact\":18446744073709551617}");
    for token in ["2", "2.0", "2e0", "20e-1"] {
        let raw = format!("{{\"class_uid\":3002,\"activity_id\":1,\"auth_protocol_id\":{token}}}");
        let p = plan.project(raw.as_bytes(), ctx.as_bytes())?;
        let candidate = p
            .candidate
            .ok_or_else(|| Error::Invalid("integral enum refused".into()))?;
        assert!(candidate.contains("18446744073709551617"));
        assert!(candidate.contains("\"protocol\":\"kerberos\""));
    }
    for token in ["2.000000000000000000001", "18446744073709551616"] {
        let raw = format!("{{\"class_uid\":3002,\"activity_id\":1,\"auth_protocol_id\":{token}}}");
        assert!(
            plan.project(raw.as_bytes(), ctx.as_bytes())?
                .candidate
                .is_none()
        );
    }
    let raw = br#"{"class_uid":3002,"activity_id":1,"auth_protocol_id":99e0}"#;
    let projected = plan.project(raw, ctx.as_bytes())?;
    let candidate = projected
        .candidate
        .ok_or_else(|| Error::Invalid("unmapped code refused".into()))?;
    assert!(candidate.contains("\"unmapped_protocol_code\":99e0"));
    Ok(())
}
#[test]
fn enumeration_admission_refuses_incomplete_duplicate_and_colliding_contracts() -> Result<(), Error>
{
    let (f, spec) = fixture()?;
    for kind in 0..8 {
        let mut bad = spec.clone();
        match kind {
            0 => {
                bad["rules"][0]["known_values"]
                    .as_array_mut()
                    .ok_or_else(|| Error::Invalid("table".into()))?
                    .pop();
            }
            1 => {
                let value = bad["rules"][0]["known_values"][0].clone();
                bad["rules"][0]["known_values"]
                    .as_array_mut()
                    .ok_or_else(|| Error::Invalid("table".into()))?
                    .push(value);
            }
            2 => bad["rules"][0]["known_values"][1]["target_value"] = json!("ntlm"),
            3 => bad["rules"][0]["source_label_field"] = json!("auth_protocol_id"),
            4 => bad["rules"][0]["target_unmapped_path"] = bad["rules"][0]["target_path"].clone(),
            5 => bad["rules"][0]["known_values"][0]["source_id"] = json!(99),
            6 => bad["rules"][0]["source_label_field"] = json!("is_mfa"),
            _ => bad["rules"][0]["source_label_field"] = json!("status"),
        }
        assert!(f.compile(&bad).is_err(), "accepted bad contract {kind}");
    }
    Ok(())
}

#[test]
fn enumeration_mixed_boolean_rules_and_later_refusals_preserve_atomicity() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    let flag = f.spec()?["rules"][0].clone();
    spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("rules".into()))?
        .insert(0, flag);
    let plan = f.compile(&spec)?;
    let ctx = context(1);
    let raw = json!({"class_uid":3002,"activity_id":1,"is_mfa":false,"auth_protocol_id":6,"auth_protocol":"OAUTH 2.0"});
    let mut expected = ctx.clone();
    expected["event"] = json!({"ecspect":{"authentication":{"mfa_used":false,"protocol":"oauth2","protocol_label":"OAUTH 2.0"}}});
    check(&plan, &raw, &ctx, &expected)?;
    let mut bad = raw;
    bad["auth_protocol"] = json!("incorrect");
    let bytes = serde_json::to_vec(&bad)?;
    let base = serde_json::to_vec(&ctx)?;
    let result = plan.project(&bytes, &base)?;
    assert!(result.candidate.is_none());
    assert!(result.report.candidate_sha256.is_none());
    Ok(())
}

#[test]
#[ignore = "explicit maintained enumeration campaign; reuses the active run"]
fn maintained_enumeration_routes_candidates_and_native_branch_constraints() -> Result<(), Error> {
    use ecspect_core::validation::ValidationPlan;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.authentication.enumerations")?;
    let selections: Vec<_> = plan.routes().iter().map(|r| r.target.clone()).collect();
    let native = ValidationPlan::compile_many(&catalogue, &selections)?;
    let mut witnesses = Vec::new();
    let mut accepted = 0;
    let mut refused = 0;
    let mut native_refused = 0;
    for activity in [0, 1, 2, 3, 4, 5, 6, 7, 99] {
        let mut base = context(activity);
        base["@timestamp"] = json!("2026-11-20T12:00:00Z");
        base["event"] = json!({"kind":"event","dataset":"qualification.authentication","category":["authentication"]});
        if activity == 2 {
            base["user"] = json!({"target":{"name":"independently-qualified-session-subject"}});
        }
        if matches!(activity, 0 | 99) {
            base["ecspect"]["normalization"]["unmapped"] = json!([{"source_field":"activity_id","reason":if activity==0{"unknown_value"}else{"unsupported"}}]);
        }
        let header = json!({"class_uid":3002,"activity_id":activity});
        let mut cases = vec![(header.clone(), base.clone(), true)];
        for (source, target, known) in PAIRS {
            for (id, caption, value) in *known {
                for label in [false, true] {
                    let mut raw = header.clone();
                    raw[format!("{source}_id")] = json!(id);
                    let mut expected = base.clone();
                    expected["event"]["ecspect"]["authentication"][*target] = json!(value);
                    if label {
                        raw[*source] = json!(caption);
                        expected["event"]["ecspect"]["authentication"][format!("{target}_label")] =
                            json!(caption);
                    }
                    cases.push((raw, expected, activity == 1 && label));
                }
            }
            for (id, caption) in [(0, "Unknown"), (99, "Vendor source 雪")] {
                for label in [false, true] {
                    let mut raw = header.clone();
                    raw[format!("{source}_id")] = json!(id);
                    let mut expected = base.clone();
                    expected["event"]["ecspect"]["authentication"]
                        [format!("unmapped_{target}_code")] = json!(id);
                    if label {
                        raw[*source] = json!(caption);
                        expected["event"]["ecspect"]["authentication"][format!("{target}_label")] =
                            json!(caption);
                    }
                    cases.push((raw, expected, activity == 1));
                }
            }
            for label in ["", "custom source label", "Kerberos", "Unknown", "Other"] {
                let mut raw = header.clone();
                raw[*source] = json!(label);
                let mut expected = base.clone();
                expected["event"]["ecspect"]["authentication"][format!("{target}_label")] =
                    json!(label);
                cases.push((raw, expected, activity == 1));
            }
            let index = plan
                .routes()
                .iter()
                .position(|r| r.source_activities.contains(&activity))
                .ok_or_else(|| Error::Invalid("route".into()))?;
            for bad in [
                json!({*target:known[0].2,format!("unmapped_{target}_code"):0}),
                json!({format!("unmapped_{target}_code"):42}),
                json!({*target:"not_in_native_vocabulary"}),
            ] {
                let mut event = base.clone();
                event["event"]["ecspect"]["authentication"] = bad;
                assert!(
                    !native[index]
                        .validate_raw(&serde_json::to_vec(&event)?)?
                        .structure_valid()
                );
                native_refused += 1;
            }
            for bad in [
                Value::Null,
                json!(true),
                json!("1"),
                json!(1.5),
                json!(-1),
                json!([]),
                json!({}),
                json!(100),
            ] {
                let mut raw = header.clone();
                raw[format!("{source}_id")] = bad;
                assert!(
                    plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&base)?)?
                        .candidate
                        .is_none()
                );
                refused += 1;
            }
        }
        // Independent simultaneous observations exercise composition across pairs.
        let mut all = header.clone();
        all["auth_protocol_id"] = json!(2);
        all["auth_protocol"] = json!("Kerberos");
        all["logon_type_id"] = json!(99);
        all["logon_type"] = json!("vendor login");
        all["account_switch_type"] = json!("Impersonate");
        let mut expected = base.clone();
        expected["event"]["ecspect"]["authentication"] = json!({"protocol":"kerberos","protocol_label":"Kerberos","unmapped_logon_type_code":99,"logon_type_label":"vendor login","account_switch_type_label":"Impersonate"});
        cases.push((all, expected, true));
        for (source, expected, retain) in cases {
            let raw = serde_json::to_vec(&source)?;
            let ctx = serde_json::to_vec(&base)?;
            let result = plan.project(&raw, &ctx)?;
            let candidate = result.candidate.as_ref().ok_or_else(|| {
                Error::Invalid(format!(
                    "maintained enum candidate refused: {:?}",
                    result.report
                ))
            })?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
            assert!(!result.report.complete_source_conversion);
            assert!(result.report.unconverted_source_attributes.is_empty());
            accepted += 1;
            if retain {
                witnesses.push(json!({"source":source,"context":base,"expected":expected,"candidate":serde_json::from_str::<Value>(candidate)?,"report":result.report}));
            }
        }
    }
    assert_eq!(accepted, 729);
    assert_eq!(refused, 216);
    assert_eq!(native_refused, 81);
    let output = env::var_os("ECSPECT_ENUMERATION_WITNESS")
        .ok_or_else(|| Error::Invalid("enum witness output required".into()))?;
    fs::write(
        output,
        serde_json::to_vec(
            &json!({"identity":plan.identity(),"accepted_cases":accepted,"refused_source_cases":refused,"refused_native_cases":native_refused,"witnesses":witnesses}),
        )?,
    )?;
    Ok(())
}

#[test]
fn enumeration_reports_branches_and_preserves_earlier_refusal_precedence() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    let flag = f.spec()?["rules"][0].clone();
    spec["rules"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("rules".into()))?
        .insert(0, flag);
    let plan = f.compile(&spec)?;
    let raw=br#"{"class_uid":3002,"activity_id":1,"is_mfa":false,"auth_protocol_id":2,"auth_protocol":"Kerberos"}"#;
    let ctx = serde_json::to_vec(&context(1))?;
    let result = plan.project(raw, &ctx)?;
    assert!(result.candidate.is_some());
    let report = serde_json::to_value(&result.report)?;
    assert_eq!(report["rules"][0]["effect"], "copy");
    assert!(report["rules"][0].get("targets").is_none());
    assert_eq!(report["rules"][1]["effect"], "project");
    assert_eq!(
        report["rules"][1]["targets"],
        json!([
            {"target_path":path("protocol"),"effect":"map"},
            {"target_path":path("protocol_label"),"effect":"copy"},
            {"target_path":path("unmapped_protocol_code"),"effect":"absent"},
        ])
    );
    let invalid =
        br#"{"class_uid":3002,"activity_id":1,"is_mfa":false,"auth_protocol_id":"incorrect"}"#;
    let mut base = context(1);
    base["event"]["ecspect"]["authentication"]["mfa_used"] = json!(true);
    let bytes = serde_json::to_vec(&base)?;
    let result = plan.project(invalid, &bytes)?;
    assert_eq!(
        serde_json::to_value(&result.report.refusal)?,
        "target_conflict"
    );
    assert_eq!(result.report.refused_rule, Some(0));
    base["event"] = json!([]);
    let bytes = serde_json::to_vec(&base)?;
    let result = plan.project(
        br#"{"class_uid":3002,"activity_id":1,"is_mfa":"invalid"}"#,
        &bytes,
    )?;
    assert_eq!(
        serde_json::to_value(&result.report.refusal)?,
        "representation"
    );
    assert_eq!(result.report.refused_rule, Some(0));
    let result = plan.project(invalid, &ctx)?;
    assert_eq!(
        serde_json::to_value(&result.report.refusal)?,
        "source_value"
    );
    assert_eq!(result.report.refused_rule, Some(1));
    assert!(result.candidate.is_none());
    assert_eq!(result.report.rules.len(), 1);
    Ok(())
}

#[test]
fn enumeration_keeps_existing_boolean_source_admission_before_owner_loading() -> Result<(), Error> {
    let f = Fixture::new()?;
    let mut spec = f.spec()?;
    spec["rules"][0]["source_field"] = json!("status_id");
    spec["rules"][0]["target_object"] = json!("objects/absent");
    let error = match f.compile(&spec) {
        Ok(_) => return Err(Error::Invalid("invalid boolean accepted".into())),
        Err(error) => error,
    };
    assert!(error.to_string().contains("identity_boolean"), "{error}");
    Ok(())
}

#[test]
fn enumeration_admission_checks_every_native_branch_and_its_selected_coverage() -> Result<(), Error>
{
    let (f, spec) = fixture()?;
    let original = ecspect_core::evaluate(&f.0.join("catalogue/object.ncl"), None)?;
    for (field, change) in [
        ("protocol", 0),
        ("protocol_label", 1),
        ("unmapped_protocol_code", 1),
        ("protocol_label", 2),
    ] {
        let mut object = original.clone();
        let target = object["fields"]
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("fields".into()))?
            .iter_mut()
            .find(|v| v["path"] == path(field))
            .ok_or_else(|| Error::Invalid("owner field".into()))?;
        match change {
            0 => target["allowed_values"] = json!(["ntlm"]),
            1 => target["type"] = json!("boolean"),
            _ => target["deprecated"] = json!(true),
        }
        fs::write(f.0.join("catalogue/object.ncl"), nickel(&object)?)?;
        assert!(f.compile(&spec).is_err(), "accepted invalid native {field}");
    }
    fs::write(f.0.join("catalogue/object.ncl"), nickel(&original)?)?;
    for (file, field) in [
        ("flags.ncl", "protocol_label"),
        ("raw.ncl", "unmapped_protocol_code"),
    ] {
        let pathname = f.0.join("catalogue").join(file);
        let original = ecspect_core::evaluate(&pathname, None)?;
        let mut changed = original.clone();
        changed["schema"]["fields"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("schema".into()))?
            .remove(&path(field));
        // Keep the remaining schema valid so a missing exclusion operand cannot
        // mask the selected-field coverage check.
        if let Some(groups) = changed["schema"]["not_together"].as_array_mut() {
            groups.retain(|group| {
                group
                    .as_array()
                    .is_none_or(|paths| !paths.contains(&json!(path(field))))
            });
        }
        fs::write(&pathname, nickel(&changed)?)?;
        let error = match f.compile(&spec) {
            Ok(_) => return Err(Error::Invalid(format!("accepted uncovered native {field}"))),
            Err(error) => error,
        };
        assert!(error.to_string().contains("every route"), "{error}");
        fs::write(&pathname, nickel(&original)?)?;
    }
    Ok(())
}

#[test]
fn enumeration_review_refuses_route_domains_that_exclude_declared_values() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    for (file, field, key, value) in [
        ("flags.ncl", "protocol", "allowed_values", json!(["ntlm"])),
        (
            "raw.ncl",
            "unmapped_protocol_code",
            "allowed_values",
            json!([0]),
        ),
        ("flags.ncl", "protocol", "max_length", json!(4)),
        ("raw.ncl", "unmapped_protocol_code", "maximum", json!(0)),
        ("flags.ncl", "protocol", "cardinality", json!("array")),
    ] {
        let pathname = f.0.join("catalogue").join(file);
        let original = ecspect_core::evaluate(&pathname, None)?;
        let mut narrowed = original.clone();
        narrowed["schema"]["fields"][path(field)][key] = value;
        fs::write(&pathname, nickel(&narrowed)?)?;
        let error = match f.compile(&spec) {
            Ok(_) => {
                return Err(Error::Invalid(format!(
                    "accepted narrowed {file}:{field}:{key}"
                )));
            }
            Err(error) => error,
        };
        assert!(error.to_string().contains("every route"), "{error}");
        fs::write(&pathname, nickel(&original)?)?;
    }
    let pathname = f.0.join("catalogue/flags.ncl");
    let original = ecspect_core::evaluate(&pathname, None)?;
    for refinement in 0..3 {
        let mut narrowed = original.clone();
        if refinement == 2 {
            narrowed["schema"]["variant"] =
                json!({"field":path("protocol"),"required":false,"cases":{"ntlm":{"fields":{}}}});
        } else if refinement == 1 {
            narrowed["requirements"]["fields"] =
                json!({path("protocol"):{"type":"keyword","allowed_values":["ntlm"]}});
        } else {
            narrowed["schema"]["if_present"] = json!({path("protocol_label"):{"fields":{path("protocol"):{"allowed_values":["ntlm"]}}}});
        }
        fs::write(&pathname, nickel(&narrowed)?)?;
        let error = match f.compile(&spec) {
            Ok(_) => {
                return Err(Error::Invalid(
                    "accepted narrowed refinement or requirement".into(),
                ));
            }
            Err(error) => error,
        };
        assert!(error.to_string().contains("every route"), "{error}");
    }
    fs::write(&pathname, nickel(&original)?)?;
    Ok(())
}

#[test]
fn enumeration_table_limit_is_checked_before_source_or_owner_evaluation() -> Result<(), Error> {
    let (f, mut spec) = fixture()?;
    spec["source"]["nickel_sha256"] = json!("invalid source pin");
    spec["rules"][0]["known_values"] = json!(
        (100..357)
            .map(|id| json!({"source_id":id,"target_value":format!("value_{id}")}))
            .collect::<Vec<_>>()
    );
    let error = match f.compile(&spec) {
        Ok(_) => return Err(Error::Invalid("oversized table accepted".into())),
        Err(error) => error,
    };
    assert!(
        error.to_string().contains("unbounded enumeration table"),
        "{error}"
    );
    Ok(())
}

// Append to tests/conversion/enumeration.rs; reuse its maintained fixtures.
// A native field may serve several source families, each with its own full table.
#[test]
fn enumeration_native_owner_may_admit_other_families_without_inventing_values() -> Result<(), Error>
{
    let (f, spec) = fixture()?;
    let pathname = f.0.join("catalogue/object.ncl");
    let mut owner = ecspect_core::evaluate(&pathname, None)?;
    let field = owner["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("owner fields".into()))?
        .iter_mut()
        .find(|v| v["path"] == path("protocol"))
        .ok_or_else(|| Error::Invalid("protocol owner".into()))?;
    field["allowed_values"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("closed owner vocabulary".into()))?
        .push(json!("other_source_protocol"));
    fs::write(&pathname, nickel(&owner)?)?;
    let plan = f.compile(&spec)?;
    let base = context(1);
    let mut expected = base.clone();
    expected["event"]["ecspect"]["authentication"]["protocol"] = json!("kerberos");
    check(
        &plan,
        &json!({"class_uid":3002,"activity_id":1,"auth_protocol_id":2}),
        &base,
        &expected,
    )?;
    let base = serde_json::to_vec(&base)?;
    let source = br#"{"class_uid":3002,"activity_id":1,"auth_protocol_id":13}"#;
    let result = plan.project(source, &base)?;
    assert!(result.candidate.is_none());
    assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
    assert_eq!(result.original, source);
    assert_eq!(result.context, base);
    Ok(())
}

#[test]
fn enumeration_native_owner_still_requires_a_closed_admitting_domain() -> Result<(), Error> {
    let (f, spec) = fixture()?;
    let pathname = f.0.join("catalogue/object.ncl");
    let original = ecspect_core::evaluate(&pathname, None)?;
    for allowed in [json!([]), json!(["ntlm"])] {
        let mut owner = original.clone();
        let field = owner["fields"]
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("owner fields".into()))?
            .iter_mut()
            .find(|v| v["path"] == path("protocol"))
            .ok_or_else(|| Error::Invalid("protocol owner".into()))?;
        field["allowed_values"] = allowed;
        fs::write(&pathname, nickel(&owner)?)?;
        assert!(
            f.compile(&spec).is_err(),
            "accepted open or insufficient owner domain"
        );
    }
    fs::write(&pathname, nickel(&original)?)?;
    let mut invalid = spec.clone();
    invalid["rules"][0]["known_values"][0]["target_value"] = json!("outside_owner");
    assert!(
        f.compile(&invalid).is_err(),
        "accepted value outside native owner"
    );
    Ok(())
}
