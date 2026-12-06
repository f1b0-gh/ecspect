//! Source-owned DNS signatures: equal observations remain distinct occurrences.
use ecspect_core::{
    Error, catalogue::Catalogue, conversion::ConversionPlan, evaluate, raw_document::RawDocument,
};
use serde_json::{Value, json};
use std::{env, path::PathBuf};

fn nickel(value: &Value) -> Result<String, Error> {
    Ok(match value {
        Value::Object(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|(key, value)| Ok(format!(
                    "{}={}",
                    serde_json::to_string(key)?,
                    nickel(value)?
                )))
                .collect::<Result<Vec<_>, Error>>()?
                .join(",")
        ),
        Value::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(nickel)
                .collect::<Result<Vec<_>, _>>()?
                .join(",")
        ),
        _ => serde_json::to_string(value)?.replace("%{", "\\%{"),
    })
}

fn context() -> Value {
    json!({"@timestamp":"2026-11-20T12:00:00Z",
        "ecspect":{"class":"dns","activity":"traffic"},
        "event":{"kind":"event","category":["network"],"dataset":"qualification.dns.tsig"},
        "network":{"protocol":"dns"},"source":{"ip":"192.0.2.20"}})
}

fn source(query: Option<Value>, response: Option<Value>) -> Value {
    let mut raw = json!({"class_uid":4003,"activity_id":6});
    for (name, section) in [
        ("query_additional", query),
        ("response_additional", response),
    ] {
        if let Some(section) = section {
            raw[name] = section;
        }
    }
    raw
}

fn fixture() -> Result<(Catalogue, Value), Error> {
    let root = env::var_os("ECSPECT_DNS_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let catalogue = Catalogue::load(&root)?;
    let spec = evaluate(
        &root.join("correspondences/native/dns_supplementary_records.ncl"),
        None,
    )?;
    Ok((catalogue, spec))
}

fn plan() -> Result<ConversionPlan, Error> {
    let (catalogue, _) = fixture()?;
    ConversionPlan::load(&catalogue, "ocsf.dns_activity.supplementary_records")
        .map_err(|e| Error::Invalid(format!("SOURCE_OWNED_TSIG_NOT_ADMITTED: {e}")))
}

fn project(plan: &ConversionPlan, raw: &Value, expected: &Value) -> Result<String, Error> {
    let input = serde_json::to_vec(raw)?;
    let base = serde_json::to_vec(&context())?;
    let result = plan.project(&input, &base)?;
    let candidate = result
        .candidate
        .ok_or_else(|| Error::Invalid(format!("TSIG refused: {:?}", result.report)))?;
    assert_eq!(serde_json::from_str::<Value>(&candidate)?, *expected);
    assert_eq!(result.original, input);
    assert_eq!(result.context, base);
    assert!(!result.report.complete_source_conversion);
    let report = serde_json::to_value(&result.report)?;
    assert_eq!(
        report["record_groups"][0]["unconverted_source_paths"],
        json!([])
    );
    let replay = plan.project(&input, candidate.as_bytes())?;
    assert_eq!(replay.candidate.as_deref(), Some(candidate.as_str()));
    assert_eq!(
        serde_json::to_value(replay.report)?["record_groups"][0]["effect"],
        "already_present"
    );
    Ok(candidate)
}

fn expected(query: Option<Value>, response: Option<Value>) -> Value {
    let mut result = context();
    let mut sections = Vec::new();
    let mut signatures = Vec::new();
    for (side, signature) in [("query", query), ("response", response)] {
        if let Some(signature) = signature {
            let mut section = json!({"side":side,"record_refs":[]});
            if !signature.is_null() {
                section["tsig_ref"] =
                    json!(format!("/ecspect/target/dns_tsig/{}", signatures.len()));
                signatures.push(signature);
            }
            result["event"]["ecspect"]["dns"][format!("{side}_additional_ref")] =
                json!(format!("/ecspect/target/dns_section/{}", sections.len()));
            sections.push(section);
        }
    }
    if !sections.is_empty() {
        result["ecspect"]["target"]["dns_supplementary_record"] = json!([]);
        result["ecspect"]["target"]["dns_section"] = json!(sections);
    }
    if !signatures.is_empty() {
        result["ecspect"]["target"]["dns_tsig"] = json!(signatures);
    }
    result
}

#[test]
fn source_owned_tsig_preserves_sections_values_replay_and_atomic_refusals() -> Result<(), Error> {
    let plan = plan()?;
    let signature = json!({"algorithm":"hmac-sha256.","key_name":"same.example.","error_id":0,"error":"NoError"});
    let normalized = json!({"algorithm":"hmac-sha256.","key_name":"same.example.","error":"no_error","error_label":"NoError"});
    let section = json!({"records":[],"tsig":signature});
    let raw = source(Some(section.clone()), Some(section.clone()));
    let want = expected(Some(normalized.clone()), Some(normalized.clone()));
    project(&plan, &raw, &want)?;
    project(
        &plan,
        &source(None, Some(section.clone())),
        &expected(None, Some(normalized.clone())),
    )?;
    project(
        &plan,
        &source(Some(json!({"records":[]})), Some(section)),
        &expected(Some(Value::Null), Some(normalized)),
    )?;
    project(
        &plan,
        &source(Some(json!({"records":[]})), None),
        &expected(Some(Value::Null), None),
    )?;

    for (id, caption, native) in [
        (0, "NoError", "no_error"),
        (16, "BADSIG", "bad_signature"),
        (17, "BADKEY", "bad_key"),
        (18, "BADTIME", "bad_time"),
    ] {
        for labeled in [false, true] {
            let mut source_tsig = json!({"error_id":id});
            let mut native_tsig = json!({"error":native});
            if labeled {
                source_tsig["error"] = json!(caption);
                native_tsig["error_label"] = json!(caption);
            }
            project(
                &plan,
                &source(Some(json!({"records":[],"tsig":source_tsig})), None),
                &expected(Some(native_tsig), None),
            )?;
        }
    }
    for (source_tsig, native_tsig) in [
        (
            json!({"error_id":99,"error":"vendor error"}),
            json!({"unmapped_error_code":99,"error_label":"vendor error"}),
        ),
        (
            json!({"key_name":"key.test"}),
            json!({"key_name":"key.test"}),
        ),
        (
            json!({"algorithm":"hmac-sha256."}),
            json!({"algorithm":"hmac-sha256."}),
        ),
        (
            json!({"key_name":"key.test","error":"source label"}),
            json!({"key_name":"key.test","error_label":"source label"}),
        ),
    ] {
        project(
            &plan,
            &source(Some(json!({"records":[],"tsig":source_tsig})), None),
            &expected(Some(native_tsig), None),
        )?;
    }
    let base = serde_json::to_vec(&context())?;
    for bad in [
        json!(null),
        json!([]),
        json!({}),
        json!({"error":"caption only"}),
        json!({"key_name":null}),
        json!({"algorithm":[]}),
        json!({"error_id":null}),
        json!({"error_id":0,"error":"Unknown"}),
        json!({"error_id":16,"error":"NoError"}),
        json!({"error_id":99}),
        json!({"error_id":99,"error":" "}),
        json!({"error_id":1}),
        json!({"error_id":0.5}),
        json!({"error_id":-1}),
        json!({"error_id":"0"}),
    ] {
        let input = serde_json::to_vec(&source(Some(json!({"records":[],"tsig":bad})), None))?;
        let result = plan.project(&input, &base)?;
        assert!(result.candidate.is_none(), "invalid TSIG accepted: {bad}");
        assert_eq!(result.original, input);
        assert_eq!(result.context, base);
    }
    for bad in [
        json!({"tsig":{"error_id":0}}),
        json!({"records":null,"tsig":{"error_id":0}}),
    ] {
        assert!(
            plan.project(&serde_json::to_vec(&source(Some(bad), None))?, &base)?
                .candidate
                .is_none()
        );
    }
    for (pointer, replacement) in [
        ("/ecspect/target/dns_tsig/0/error", json!("bad_key")),
        (
            "/ecspect/target/dns_section/0/tsig_ref",
            json!("/ecspect/target/dns_tsig/1"),
        ),
        ("/ecspect/target/dns_section/0/side", json!("response")),
    ] {
        let mut conflict = want.clone();
        *conflict
            .pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid("conflict fixture".into()))? = replacement;
        assert!(
            plan.project(&serde_json::to_vec(&raw)?, &serde_json::to_vec(&conflict)?)?
                .candidate
                .is_none()
        );
    }
    // No normalization of unrelated numbers through serde_json's floating point representation.
    let exact = base
        .strip_suffix(b"}")
        .ok_or_else(|| Error::Invalid("context object".into()))?;
    let mut exact = exact.to_vec();
    exact.extend_from_slice(b",\"metric\":18446744073709551617}");
    let raw_bytes = serde_json::to_vec(&raw)?;
    let result = plan.project(&raw_bytes, &exact)?;
    let candidate = result
        .candidate
        .ok_or_else(|| Error::Invalid("exact context refused".into()))?;
    assert_eq!(
        RawDocument::parse(candidate.as_bytes())?
            .root()
            .get("metric")
            .and_then(|v| v.number_token()),
        Some("18446744073709551617")
    );
    Ok(())
}

#[test]
fn signatures_and_nonempty_records_preserve_ownership_for_every_dns_activity() -> Result<(), Error>
{
    let plan = plan()?;
    for field in ["algorithm", "key_name", "error_id", "error"] {
        let query = format!("query_additional.tsig.{field}");
        let response = format!("response_additional.tsig.{field}");
        let description = plan
            .source_descriptions()
            .get(&query)
            .ok_or_else(|| Error::Invalid(format!("missing source meaning: {query}")))?;
        assert!(!description.trim().is_empty());
        assert_eq!(Some(description), plan.source_descriptions().get(&response));
    }
    for (activity, action) in [
        (0, None),
        (1, Some("query")),
        (2, Some("response")),
        (6, Some("traffic")),
        (99, None),
    ] {
        let raw = format!(
            r#"{{"class_uid":4003,"activity_id":{activity},
            "authority":[{{"rdata":"same"}}],
            "query_additional":{{"records":[{{"rdata":"same","ttl":18446744073709551617}}],
                "tsig":{{"error_id":0,"key_name":"same.test","vendor/raw~":"retained"}}}},
            "response_additional":{{"records":[{{"rdata":"same","ttl":2.30e2}},{{"rdata":"same"}}],
                "tsig":{{"error_id":99,"error":"vendor condition","key_name":"same.test"}}}}}}"#
        );
        let mut base = context();
        if let Some(action) = action {
            base["ecspect"]["activity"] = json!(action);
        } else {
            base["ecspect"] = json!({"normalization":{"unmapped":[{
                "source_field":"activity_id",
                "reason":if activity == 0 {"unknown_value"} else {"unsupported"}
            }]}});
            base["event"]["ecspect"]["dns"]["primary_role"] = json!("dns");
        }
        let mut want = base.clone();
        want["event"]["ecspect"]["dns"] = json!({
            "authority_refs":["/ecspect/target/dns_supplementary_record/0"],
            "query_additional_ref":"/ecspect/target/dns_section/0",
            "response_additional_ref":"/ecspect/target/dns_section/1"
        });
        if action.is_none() {
            want["event"]["ecspect"]["dns"]["primary_role"] = json!("dns");
            for (owner, field) in [
                ("/ecspect/normalization", "unmapped"),
                ("/event/ecspect/dns", "primary_role"),
            ] {
                let mut incomplete = base.clone();
                incomplete
                    .pointer_mut(owner)
                    .and_then(Value::as_object_mut)
                    .ok_or_else(|| Error::Invalid("unclassified context fixture".into()))?
                    .remove(field);
                let incomplete_bytes = serde_json::to_vec(&incomplete)?;
                let refused = plan.project(raw.as_bytes(), &incomplete_bytes)?;
                assert!(refused.candidate.is_none());
                assert_eq!(
                    serde_json::to_value(refused.report.refusal)?,
                    "target_invalid"
                );
            }
        }
        want["ecspect"]["target"] = json!({
            "dns_supplementary_record":[
                {"section":"authority","data":"same"},
                {"section":"query_additional","data":"same","ttl_decimal":"18446744073709551617"},
                {"section":"response_additional","data":"same","ttl_decimal":"230"},
                {"section":"response_additional","data":"same"}
            ],
            "dns_section":[
                {"side":"query","record_refs":["/ecspect/target/dns_supplementary_record/1"],
                 "tsig_ref":"/ecspect/target/dns_tsig/0"},
                {"side":"response","record_refs":["/ecspect/target/dns_supplementary_record/2",
                    "/ecspect/target/dns_supplementary_record/3"],"tsig_ref":"/ecspect/target/dns_tsig/1"}
            ],
            "dns_tsig":[{"error":"no_error","key_name":"same.test"},
                        {"unmapped_error_code":99,"error_label":"vendor condition","key_name":"same.test"}]
        });
        let bytes = serde_json::to_vec(&base)?;
        let result = plan.project(raw.as_bytes(), &bytes)?;
        let candidate = result
            .candidate
            .as_deref()
            .ok_or_else(|| Error::Invalid(format!("activity {activity}: {:?}", result.report)))?;
        assert_eq!(serde_json::from_str::<Value>(candidate)?, want);
        assert_eq!(result.original, raw.as_bytes());
        assert_eq!(result.context, bytes);
        assert!(!result.report.complete_source_conversion);
        let report = serde_json::to_value(&result.report)?;
        let group = &report["record_groups"][0];
        assert_eq!(
            group["unconverted_source_paths"],
            json!(["/query_additional/tsig/vendor~1raw~0"])
        );
        for (index, side, leaf, effect) in [
            (0, "query", "error", "map"),
            (1, "response", "unmapped_error_code", "copy"),
        ] {
            let singleton = &group["singletons"][index];
            assert_eq!(
                singleton["source_pointer"],
                format!("/{side}_additional/tsig")
            );
            assert_eq!(
                singleton["target_pointer"],
                format!("/ecspect/target/dns_tsig/{index}")
            );
            assert_eq!(
                singleton["reference_pointer"],
                format!("/ecspect/target/dns_section/{index}/tsig_ref")
            );
            let fields = singleton["fields"]
                .as_array()
                .ok_or_else(|| Error::Invalid("singleton field provenance".into()))?;
            assert!(fields.iter().any(|f| f["source_pointer"]
                == format!("/{side}_additional/tsig/error_id")
                && f["target_pointer"] == format!("/ecspect/target/dns_tsig/{index}/{leaf}")
                && f["effect"] == effect));
        }
        let replay = plan.project(raw.as_bytes(), candidate.as_bytes())?;
        assert_eq!(replay.candidate.as_deref(), Some(candidate));
        assert_eq!(
            serde_json::to_value(replay.report)?["record_groups"][0]["effect"],
            "already_present"
        );
        let mut wrong = want.clone();
        wrong["ecspect"]["target"]["dns_section"][1]["tsig_ref"] =
            json!("/ecspect/target/dns_tsig/0");
        assert!(
            plan.project(raw.as_bytes(), &serde_json::to_vec(&wrong)?)?
                .candidate
                .is_none()
        );
    }
    Ok(())
}

#[test]
fn singleton_admission_refuses_unbounded_or_conflicting_declarations() -> Result<(), Error> {
    let (catalogue, spec) = fixture()?;
    let child = spec["record_groups"][0]["parent"]["singletons"][0].clone();
    for case in 0..9 {
        let mut bad = spec.clone();
        let parent = &mut bad["record_groups"][0]["parent"];
        match case {
            0 => parent["singletons"] = json!(vec![child.clone(); 5]),
            1 => parent["singletons"] = json!([child.clone(), child.clone()]),
            2 => parent["singletons"][0]["reference"] = json!("side"),
            3 => parent["singletons"][0]["reference"] = json!("record_refs"),
            4 => parent["singletons"][0]["source_field"] = json!("records"),
            5 => {
                parent["singletons"][0]["fields"] = json!([]);
                parent["singletons"][0]["enumerations"] = json!([]);
            }
            6 => {
                parent["singletons"][0]["fields"] = json!(
                    (0..33)
                        .map(
                            |i| json!({"source":format!("field_{i}"),"target":format!("field_{i}")})
                        )
                        .collect::<Vec<_>>()
                )
            }
            7 => {
                parent["singletons"][0]["enumerations"] =
                    json!(vec![child["enumerations"][0].clone(); 9])
            }
            _ => {
                parent["singletons"][0]["enumerations"][0]["known_values"] = json!(
                    (100..357)
                        .map(|i| json!({"source_id":i,"target_value":format!("value_{i}")}))
                        .collect::<Vec<_>>()
                )
            }
        }
        assert!(
            ConversionPlan::compile(&catalogue, nickel(&bad)?.as_bytes()).is_err(),
            "invalid singleton declaration {case} admitted"
        );
    }
    Ok(())
}

#[test]
fn escaped_unconverted_signature_paths_obey_aggregate_report_budget() -> Result<(), Error> {
    let plan = plan()?;
    // Event JSON and conversion reports are bounded to 1 MiB. Catalogue source
    // compilation uses a different budget; it must not determine this fixture.
    assert_eq!(
        ecspect_core::raw_document::Limits::default().max_bytes,
        1024 * 1024
    );
    for count in [200, 300] {
        let mut signature = serde_json::Map::from_iter([("error_id".to_owned(), json!(0))]);
        // Escaping '/' as '~1' doubles the key portion of report pointers.
        let prefix = "/".repeat(2000);
        for index in 0..count {
            signature.insert(format!("{prefix}{index}"), json!(false));
        }
        let raw = serde_json::to_vec(&source(Some(json!({"records":[],"tsig":signature})), None))?;
        assert!(raw.len() < 1024 * 1024);
        RawDocument::parse(&raw)?;
        let base = serde_json::to_vec(&context())?;
        let result = plan.project(&raw, &base)?;
        if count == 200 {
            assert!(
                result.candidate.is_some(),
                "bounded report refused: {:?}",
                result.report.refusal
            );
            let report = serde_json::to_value(&result.report)?;
            assert_eq!(
                report["record_groups"][0]["unconverted_source_paths"]
                    .as_array()
                    .map(Vec::len),
                Some(200)
            );
            assert!(result.report.refusal.is_none());
        } else {
            assert!(
                result.candidate.is_none(),
                "amplified path report escaped aggregate budget"
            );
            assert_eq!(serde_json::to_value(result.report.refusal)?, "output_limit");
        }
        assert_eq!(result.original, raw);
        assert_eq!(result.context, base);
    }
    Ok(())
}
