use ecspect_core::{
    Error, model::fields::FieldSchema, raw_document::RawDocument, validation::SchemaCompiler,
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::OnceLock};

fn compiler() -> Result<&'static SchemaCompiler, Error> {
    static COMPILER: OnceLock<Result<SchemaCompiler, Error>> = OnceLock::new();
    COMPILER
        .get_or_init(|| SchemaCompiler::new(BTreeMap::new()))
        .as_ref()
        .map_err(|e| Error::Invalid(e.to_string()))
}
fn schema(value: Value) -> Result<FieldSchema, Error> {
    Ok(serde_json::from_value(value)?)
}

#[test]
fn reusable_plan_preserves_numeric_domains_and_required_paths() -> Result<(), Error> {
    let plan = compiler()?.compile(schema(json!({"format_version":1,"fields":{
        "network.bytes":{"required":true,"cardinality":"scalar","minimum":0},
        "source.ip":{"required":true,"cardinality":"scalar"},
        "event.category":{"required":true,"allowed_values":["network"]}
    }}))?)?;
    for input in [
        r#"{"network":{"bytes":9223372036854775807.0},"source":{"ip":"::1"},"event":{"category":["network"]}}"#,
        r#"{"network":{"bytes":9007199254740993},"source":{"ip":"192.0.2.1"},"event":{"category":["network"]}}"#,
    ] {
        assert!(
            plan.validate(&RawDocument::parse(input.as_bytes())?)
                .is_empty(),
            "{input}"
        );
    }
    for input in [
        r#"{"network":{"bytes":9223372036854775808},"source":{"ip":"::1"},"event":{"category":["network"]}}"#,
        r#"{"network":{"bytes":9007199254740993.1},"source":{"ip":"::1"},"event":{"category":["network"]}}"#,
        r#"{"network":{"bytes":-1},"source":{"ip":"::1"},"event":{"category":["network"]}}"#,
        r#"{"network":{"bytes":1},"source":{"ip":"999.1.2.3"},"event":{"category":["network"]}}"#,
        r#"{"network":{"bytes":1},"source":{"ip":"::1"},"event":{"category":"network"}}"#,
        r#"{"network":{"bytes":1},"source":{"ip":"::1"},"event":{"category":["authentication"]}}"#,
        r#"{"network":null,"source":{"ip":"::1"},"event":{"category":["network"]}}"#,
        r#"{}"#,
    ] {
        assert!(
            !plan
                .validate(&RawDocument::parse(input.as_bytes())?)
                .is_empty(),
            "{input}"
        );
    }
    Ok(())
}

#[test]
fn per_element_rules_and_presence_groups_keep_array_owners() -> Result<(), Error> {
    let plan = compiler()?.compile(schema(json!({"format_version":1,"fields":{
        "dns.answers":{"required":true,"cardinality":"array","min_items":1,"fields":{
            "name":{"cardinality":"scalar","min_length":1},"data":{"cardinality":"scalar"}},
            "any_of":[["name","data"]]},
        "user.name":{"cardinality":"scalar"},"user.id":{"cardinality":"scalar"}
    },"one_of":[["user.name"],["user.id"]]}))?)?;
    let good =
        br#"{"dns":{"answers":[{"name":"example.test","data":"192.0.2.1"}]},"user":{"id":"a"}}"#;
    assert!(plan.validate(&RawDocument::parse(good)?).is_empty());
    for bad in [
        r#"{"dns":{"answers":[{"name":"example.test"},{"data":"192.0.2.1"}]},"user":{"id":"a"}}"#,
        r#"{"dns":{"answers":[]},"user":{"id":"a"}}"#,
        r#"{"dns":{"answers":[{"name":"example.test","data":"192.0.2.1"}]},"user":{"id":"a","name":"b"}}"#,
    ] {
        assert!(
            !plan
                .validate(&RawDocument::parse(bad.as_bytes())?)
                .is_empty(),
            "{bad}"
        );
    }
    Ok(())
}

#[test]
fn compilation_refuses_incoherent_or_unimplemented_rules() -> Result<(), Error> {
    for value in [
        json!({"format_version":2,"fields":{"user.name":{}}}),
        json!({"format_version":1,"fields":{"unknown.field":{}}}),
        json!({"format_version":1,"fields":{"network.bytes":{"minimum":2,"maximum":1}}}),
        json!({"format_version":1,"fields":{"user.name":{"minimum":0}}}),
        json!({"format_version":1,"fields":{"event.category":{"cardinality":"scalar"}}}),
        json!({"format_version":1,"fields":{"dns.answers.name":{"required":true}}}),
        json!({"format_version":1,"fields":{"user.name":{}},"any_of":[["missing"]]}),
        json!({"format_version":1,"fields":{"user.name":{"raw_type":"json"}}}),
    ] {
        assert!(
            compiler()?.compile(schema(value.clone())?).is_err(),
            "{value}"
        );
    }
    Ok(())
}

#[test]
fn integer_constraints_must_leave_at_least_one_native_value() -> Result<(), Error> {
    for bounds in [
        json!({"minimum":0.1,"maximum":0.9}),
        json!({"minimum":18446744073709551615_u64}),
        json!({"maximum":-1e30}),
    ] {
        assert!(
            compiler()?
                .compile(schema(
                    json!({"format_version":1,"fields":{"network.bytes":bounds}})
                )?)
                .is_err()
        );
    }
    let plan = compiler()?.compile(schema(
        json!({"format_version":1,"fields":{"network.bytes":{"minimum":0.1,"maximum":1.1}}}),
    )?)?;
    assert!(
        plan.validate(&RawDocument::parse(br#"{"network":{"bytes":1}}"#)?)
            .is_empty()
    );
    Ok(())
}

#[test]
fn presence_group_admission_preserves_union_and_exclusion_semantics() -> Result<(), Error> {
    for rule in [
        json!({"any_of":[["user.name"],["user.name"]]}),
        json!({"dependent_any_of":{"user.name":[["user.name"],["user.name"]]}}),
    ] {
        let mut value = json!({"format_version":1,"fields":{"user.name":{"cardinality":"scalar"}}});
        for (key, entry) in rule
            .as_object()
            .ok_or_else(|| Error::Invalid("test rule".into()))?
        {
            value[key] = entry.clone();
        }
        compiler()?.compile(schema(value)?)?;
    }
    for rule in [
        json!({"one_of":[["user.name"],["user.name"]]}),
        json!({"not_together":[["user.name"]]}),
    ] {
        let mut value = json!({"format_version":1,"fields":{"user.name":{"cardinality":"scalar"}}});
        for (key, entry) in rule
            .as_object()
            .ok_or_else(|| Error::Invalid("test rule".into()))?
        {
            value[key] = entry.clone();
        }
        assert!(compiler()?.compile(schema(value)?).is_err());
    }
    Ok(())
}

#[test]
fn variants_intersect_common_rules_and_distinguish_missing_from_invalid_tags() -> Result<(), Error>
{
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{
        "event.outcome":{"cardinality":"scalar"},"user.name":{"cardinality":"scalar","max_length":6}},
        "variant":{"field":"event.outcome","required":false,"cases":{
            "success":{"fields":{"user.name":{"required":true,"cardinality":"scalar","min_length":2},"trace.id":{"required":true,"cardinality":"scalar"}}},
            "failure":{"fields":{"error.message":{"required":true,"cardinality":"scalar"}},"forbidden":["trace.id"]}},
            "untagged":{"fields":{"message":{"required":true,"cardinality":"scalar"}}}}}))?)?;
    for input in [
        r#"{"event":{"outcome":"success"},"user":{"name":"alice"},"trace":{"id":"1"}}"#,
        r#"{"event":{"outcome":"failure"},"error":{"message":"bad"}}"#,
        r#"{"message":"untagged"}"#,
    ] {
        assert!(
            plan.validate(&RawDocument::parse(input.as_bytes())?)
                .is_empty(),
            "{input}"
        );
    }
    for input in [
        r#"{"event":{"outcome":"success"},"user":{"name":"a"},"trace":{"id":"1"}}"#,
        r#"{"event":{"outcome":"success"},"user":{"name":"toolong"},"trace":{"id":"1"}}"#,
        r#"{"event":{"outcome":"failure"},"error":{"message":"bad"},"trace":{"id":"1"}}"#,
        r#"{"event":{"outcome":"unknown"},"message":"untagged"}"#,
        r#"{"event":{"outcome":null},"message":"untagged"}"#,
        r#"{}"#,
    ] {
        assert!(
            !plan
                .validate(&RawDocument::parse(input.as_bytes())?)
                .is_empty(),
            "{input}"
        );
    }
    Ok(())
}

#[test]
fn conditional_routes_cannot_cross_a_common_array_owner() -> Result<(), Error> {
    let value = json!({"format_version":1,"fields":{"event.outcome":{"cardinality":"scalar"},"user":{"cardinality":"array","fields":{"id":{"cardinality":"scalar"}}}},"variant":{"field":"event.outcome","cases":{"success":{"fields":{"user.name":{"required":true,"cardinality":"scalar"}}}}}});
    assert!(compiler()?.compile(schema(value)?).is_err());
    Ok(())
}

#[test]
fn independent_value_selectors_and_presence_conditions_only_refine_common_fields()
-> Result<(), Error> {
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{
        "event.outcome":{"cardinality":"scalar"},"user.name":{"cardinality":"scalar","min_length":1},
        "source.ip":{"cardinality":"scalar"},"trace.id":{"cardinality":"scalar"}},
        "value_variants":[{"field":"event.outcome","required":false,"cases":{
            "success":{"fields":{"user.name":{"required":true,"cardinality":"scalar","min_length":3}}},
            "failure":{"forbidden":["trace.id"]}}}],
        "if_present":{"source.ip":{"fields":{"trace.id":{"required":true,"cardinality":"scalar"}}}}}))?)?;
    for input in [
        r#"{}"#,
        r#"{"event":{"outcome":"success"},"user":{"name":"alice"}}"#,
        r#"{"source":{"ip":"::1"},"trace":{"id":"t"}}"#,
    ] {
        assert!(
            plan.validate(&RawDocument::parse(input.as_bytes())?)
                .is_empty(),
            "{input}"
        );
    }
    for input in [
        r#"{"event":{"outcome":"success"},"user":{"name":"al"}}"#,
        r#"{"event":{"outcome":"failure"},"trace":{"id":"t"}}"#,
        r#"{"source":{"ip":"::1"}}"#,
        r#"{"user":{"name":""}}"#,
    ] {
        assert!(
            !plan
                .validate(&RawDocument::parse(input.as_bytes())?)
                .is_empty(),
            "{input}"
        );
    }
    let invalids = [
        json!({"value_variants":[{"field":"event.outcome","cases":{"success":{"fields":{"user.id":{}}}}}]}),
        json!({"if_present":{"source.ip":{"fields":{"user.id":{}}}}}),
        json!({"if_present":{"missing":{"fields":{"user.name":{"required":true}}}}}),
    ];
    for rule in invalids {
        let mut value = json!({"format_version":1,"fields":{"event.outcome":{"cardinality":"scalar"},"source.ip":{},"user.name":{}}});
        for (key, entry) in rule
            .as_object()
            .ok_or_else(|| Error::Invalid("test rule".into()))?
        {
            value[key] = entry.clone();
        }
        assert!(compiler()?.compile(schema(value)?).is_err());
    }
    Ok(())
}

#[test]
fn value_dependencies_keep_exact_literals_and_item_scoped_contains() -> Result<(), Error> {
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{
        "network.bytes":{"cardinality":"scalar"},"trace.id":{"cardinality":"scalar"},
        "dns.answers":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"},"data":{"cardinality":"scalar"}}},
        "source.ip":{"cardinality":"scalar"}},"dependent_values":[
            {"field":"network.bytes","equals":9007199254740993_u64,"any_of":[["trace.id"]]},
            {"field":"dns.answers","contains":{"field":"type","equals":"A"},"any_of":[["source.ip"]]}
        ]}))?)?;
    for input in [
        r#"{}"#,
        r#"{"network":{"bytes":9007199254740992}}"#,
        r#"{"network":{"bytes":9007199254740993.0},"trace":{"id":"t"}}"#,
        r#"{"dns":{"answers":[{"type":"AAAA"}]}}"#,
        r#"{"dns":{"answers":[{"type":"A"}]},"source":{"ip":"::1"}}"#,
    ] {
        assert!(
            plan.validate(&RawDocument::parse(input.as_bytes())?)
                .is_empty(),
            "{input}"
        );
    }
    for input in [
        r#"{"network":{"bytes":9007199254740993}}"#,
        r#"{"dns":{"answers":[{"type":"AAAA"},{"type":"A"}]}}"#,
    ] {
        assert!(
            !plan
                .validate(&RawDocument::parse(input.as_bytes())?)
                .is_empty(),
            "{input}"
        );
    }
    for dependency in [
        json!({"field":"network.bytes","equals":1,"contains":{"equals":1},"any_of":[["trace.id"]]}),
        json!({"field":"network.bytes","equals":1.5,"any_of":[["trace.id"]]}),
        json!({"field":"network.bytes","contains":{"equals":1},"any_of":[["trace.id"]]}),
        json!({"field":"network.bytes","equals":1,"any_of":[["missing"]]}),
    ] {
        let value = json!({"format_version":1,"fields":{"network.bytes":{"cardinality":"scalar"},"trace.id":{}},"dependent_values":[dependency]});
        assert!(compiler()?.compile(schema(value)?).is_err());
    }
    Ok(())
}

#[test]
fn lexical_domains_preserve_source_patterns_without_reinterpreting_them() -> Result<(), Error> {
    for (lexical, value, accepted) in [
        (
            "uuid",
            "prefix 12345678-abcd-ABCD-1234-0123456789ab suffix",
            true,
        ),
        ("uuid", "12345678", false),
        ("x509_serial", "00abcd", true),
        ("x509_serial", "00ABCD", false),
        ("x509_serial", "abcd\n", false),
        ("ocsf_email", "a+b@example.test", true),
        ("ocsf_email", "a@example.test\n", false),
        ("ocsf_datetime", "2026-99-99T88:99:99", true),
        ("ocsf_datetime", "٢٠٢٦-11-19T00:00:00", false),
        ("ocsf_mac", "aa-bb:cc-dd:ee-ff", true),
        ("ocsf_mac", "aabbccddeeff", false),
        ("ocsf_ip", "\u{feff}192.0.2.1\u{feff}", true),
        ("ocsf_ip", "\u{85}192.0.2.1\u{85}", false),
        ("ocsf_ip", "1x2x3x4", true),
        ("ocsf_bytestring", "YQ==", true),
        ("ocsf_bytestring", "YWJj", false),
        ("integer_decimal", "-3", true),
        ("integer_decimal", "-0", false),
        ("integer_decimal", "00", false),
        ("long_decimal", "9223372036854775807", true),
        ("long_decimal", "9223372036854775808", false),
        ("long_decimal", "-9223372036854775808", true),
        ("nonnegative_integer_decimal", "0", true),
        ("nonnegative_integer_decimal", "-1", false),
        ("json_number", "-0.01e+9999", true),
        ("json_number", "+1", false),
        ("json_number", "1\n", false),
        ("json_object_prefix", "\t {", true),
        ("json_object_prefix", " []", false),
        ("environment_binding", "a=x\ny", true),
        ("environment_binding", "novalue", false),
        ("data_stream_namespace", "logs_é", true),
        ("data_stream_namespace", "Logs", false),
        ("data_stream_namespace", "logs-x", false),
        ("data_stream_namespace", "", true),
    ] {
        let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{"user.name":{"required":true,"cardinality":"scalar","lexical":lexical}}}))?)?;
        let raw = serde_json::to_vec(&json!({"user":{"name":value}}))?;
        let findings = plan.validate(&RawDocument::parse(&raw)?);
        assert_eq!(
            findings.is_empty(),
            accepted,
            "{lexical}: {value:?}: {findings:?}"
        );
    }
    Ok(())
}

#[test]
fn date_representations_keep_native_domains_and_ordered_source_forms() -> Result<(), Error> {
    for (rule, good, bad) in [
        (
            json!({"required":true,"cardinality":"scalar","date_encoding":"epoch_millis","minimum":0}),
            vec!["0", "9223372036854775807.0"],
            vec![
                "-1",
                "9223372036854775808",
                r#""2026-11-19T12:00:00Z""#,
                "[]",
            ],
        ),
        (
            json!({"required":true,"date_pair":true}),
            vec![
                "0",
                r#""2026-11-19T12:00:00Z""#,
                r#"[0,"2026-11-19T12:00:00Z"]"#,
            ],
            vec![
                "[]",
                "[0,1]",
                r#"["2026-11-19T12:00:00Z",0]"#,
                r#"[0,"bad"]"#,
            ],
        ),
    ] {
        let plan = compiler()?.compile(schema(
            json!({"format_version":1,"fields":{"file.created":rule}}),
        )?)?;
        for (inputs, accepted) in [(good, true), (bad, false)] {
            for value in inputs {
                let raw = format!("{{\"file\":{{\"created\":{value}}}}}");
                assert_eq!(
                    plan.validate(&RawDocument::parse(raw.as_bytes())?)
                        .is_empty(),
                    accepted,
                    "{value}"
                );
            }
        }
    }
    for rule in [
        json!({"date_encoding":"epoch_millis"}),
        json!({"cardinality":"scalar","date_pair":true}),
        json!({"cardinality":"scalar","date_encoding":"epoch_millis","allowed_values":["2026-11-19T12:00:00Z"]}),
        json!({"cardinality":"scalar","date_encoding":"epoch_millis","allowed_values":[1.0]}),
    ] {
        assert!(
            compiler()?
                .compile(schema(
                    json!({"format_version":1,"fields":{"file.created":rule}})
                )?)
                .is_err()
        );
    }
    let conditional = json!({"format_version":1,"fields":{"file.created":{"cardinality":"scalar"},"user.id":{}},"if_present":{"user.id":{"fields":{"file.created":{"cardinality":"scalar","date_encoding":"epoch_millis"}}}}});
    assert!(compiler()?.compile(schema(conditional)?).is_err());
    Ok(())
}

#[test]
fn keyword_tuples_keep_position_and_common_constraints() -> Result<(), Error> {
    let rule = json!({"required":true,"cardinality":"array","keyword_tuple":["uuid",{"allowed_values":["a","b"]},"long_decimal"],"min_length":1});
    let plan = compiler()?.compile(schema(
        json!({"format_version":1,"fields":{"user.id":rule}}),
    )?)?;
    let uuid = "prefix 12345678-abcd-ABCD-1234-0123456789ab suffix";
    for (values, accepted) in [
        (json!([uuid, "a", "-9223372036854775808"]), true),
        (json!([uuid, "b", "9223372036854775807"]), true),
        (json!([uuid, "c", "0"]), false),
        (json!([uuid, "a", "9223372036854775808"]), false),
        (json!([uuid, "a", 0]), false),
        (json!([uuid, "a"]), false),
        (json!([uuid, "a", "0", "extra"]), false),
    ] {
        let raw = serde_json::to_vec(&json!({"user":{"id":values}}))?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&raw)?).is_empty(),
            accepted,
            "{values}"
        );
    }
    for rule in [
        json!({"cardinality":"array","keyword_tuple":[]}),
        json!({"keyword_tuple":["string"]}),
        json!({"cardinality":"array","keyword_tuple":["string"],"min_items":1}),
        json!({"cardinality":"array","keyword_tuple":[{"allowed_values":["a","a"]}]}),
    ] {
        assert!(
            compiler()?
                .compile(schema(
                    json!({"format_version":1,"fields":{"user.id":rule}})
                )?)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn date_text_requires_rfc3339_and_utc_leap_second_position() -> Result<(), Error> {
    let plan = compiler()?.compile(schema(json!({"format_version":1,"fields":{"@timestamp":{"required":true,"cardinality":"scalar"}}}))?)?;
    for (text, accepted) in [
        ("2026-11-19 12:00:00Z", false),
        ("2026-11-19T12:00:60Z", false),
        ("2026-11-19T23:59:60Z", true),
        ("2026-11-20T01:59:60+02:00", true),
        ("2026-11-20T01:58:60+02:00", false),
        ("0000-01-01T00:00:00Z", true),
        ("2026-11-19t12:00:00z", true),
        ("2026-11-19T12:00:00-00:00", true),
        ("2026-11-19T12:00:00.123456789012Z", true),
        ("2026-11-19T12:00:00Z\n", false),
    ] {
        let raw = serde_json::to_vec(&json!({"@timestamp":text}))?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&raw)?).is_empty(),
            accepted,
            "{text}"
        );
    }
    Ok(())
}

#[test]
fn source_enums_preserve_integer_tokens_and_strict_timestamp_literals() -> Result<(), Error> {
    let compiler = compiler()?;
    for (path, value) in [
        ("network.bytes", json!(1.0)),
        ("file.created", json!(1.0)),
        ("file.created", json!("2026-11-19 12:00:00Z")),
        ("file.created", json!("0000-01-01T00:00:00Z")),
        ("file.created", json!("2026-11-19T23:59:60Z")),
        ("file.created", json!("2026-11-19T12:00:00-00:00")),
        ("file.created", json!("2026-11-19T12:00:00.1234567890Z")),
    ] {
        for keyword in ["allowed_values", "contains_any"] {
            assert!(compiler.compile(schema(json!({"format_version":1,"fields":{path:{"cardinality":"scalar",keyword:[value]}}}))?).is_err(),"{path}: {keyword}: {value}");
        }
    }
    Ok(())
}

#[test]
fn geo_points_preserve_exact_bounds_and_coordinate_collection_distinction() -> Result<(), Error> {
    for (cardinality, values) in [
        (
            "scalar",
            vec![
                ("[180,90]", true),
                ("[-180,-90,1]", true),
                (r#"{"lon":0,"lat":90}"#, true),
                (r#"{"type":"Point","coordinates":[1,2]}"#, true),
                (r#""u09tv""#, true),
                (r#""U09TV""#, false),
                ("[1,90.00000000000000001]", false),
                ("[180.00000000000000001,0]", false),
                (r#"{"lon":0,"lat":0,"extra":1}"#, false),
                ("[[1,2]]", false),
            ],
        ),
        (
            "array",
            vec![("[[1,2]]", true), ("[1,2]", false), ("[]", true)],
        ),
        (
            "native",
            vec![
                ("[1,2]", true),
                ("[[1,2],[3,4]]", true),
                ("[]", true),
                ("[1,2,3,4]", false),
            ],
        ),
    ] {
        let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{"source.geo.location":{"cardinality":cardinality,"required":true}}}))?)?;
        for (token, accepted) in values {
            let raw = format!("{{\"source\":{{\"geo\":{{\"location\":{token}}}}}}}");
            assert_eq!(
                plan.validate(&RawDocument::parse(raw.as_bytes())?)
                    .is_empty(),
                accepted,
                "{cardinality}: {token}"
            );
        }
    }
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{"source.geo.location":{"allowed_values":[[1,2],{"lat":0,"lon":1}]}}}))?)?;
    for (token, accepted) in [
        ("[1.0,2.0]", true),
        (r#"{"lon":1.0,"lat":0}"#, true),
        ("[2,1]", false),
        ("[[1,2],[3,4]]", false),
    ] {
        let raw = format!("{{\"source\":{{\"geo\":{{\"location\":{token}}}}}}}");
        assert_eq!(
            plan.validate(&RawDocument::parse(raw.as_bytes())?)
                .is_empty(),
            accepted,
            "{token}"
        );
    }
    for rule in [
        json!({"allowed_values":[[1,91]]}),
        json!({"contains_any":[[1,2]]}),
        json!({"minimum":0}),
        json!({"min_length":1}),
    ] {
        assert!(
            compiler()?
                .compile(schema(
                    json!({"format_version":1,"fields":{"source.geo.location":rule}})
                )?)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn variant_counts_apply_to_whole_collection_and_scalar_occurrence() -> Result<(), Error> {
    for cardinality in ["array", "scalar_or_array"] {
        let rule = json!({"cardinality":cardinality,"required":true,"fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","required":false,"cases":{"A":{},"AAAA":{}}},"variant_counts":{"A":{"min":1,"max":1},"AAAA":{"max":0}}});
        let plan = compiler()?.compile(schema(
            json!({"format_version":1,"fields":{"dns.question":rule}}),
        )?)?;
        for (value, accepted) in [
            (json!([{"type":"A"}]), true),
            (json!([{"type":"A"},{}]), true),
            (json!([{"type":"AAAA"}]), false),
            (json!([{"type":"A"},{"type":"A"}]), false),
            (json!([]), false),
            (json!({"type":"A"}), cardinality == "scalar_or_array"),
            (json!({}), false),
        ] {
            let raw = serde_json::to_vec(&json!({"dns":{"question":value}}))?;
            assert_eq!(
                plan.validate(&RawDocument::parse(&raw)?).is_empty(),
                accepted,
                "{cardinality}: {value}"
            );
        }
    }
    for counts in [
        json!({"A":{}}),
        json!({"B":{"min":1}}),
        json!({"A":{"min":2,"max":1}}),
    ] {
        assert!(compiler()?.compile(schema(json!({"format_version":1,"fields":{"dns.answers":{"fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"A":{}}},"variant_counts":counts}}}))?).is_err());
    }
    Ok(())
}

#[test]
fn field_number_constraints_preserve_unbounded_decimal_tokens() -> Result<(), Error> {
    // The full publication finite-number gate is separate from FieldSchema's
    // unconstrained numeric domain; this plan must not silently round tokens.
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{"event.risk_score":{"cardinality":"scalar"},"source.geo.location":{"cardinality":"scalar"}}}))?)?;
    for raw in [
        r#"{"event":{"risk_score":1e400}}"#,
        r#"{"source":{"geo":{"location":[1,2,1e400]}}}"#,
    ] {
        assert!(
            plan.validate(&RawDocument::parse(raw.as_bytes())?)
                .is_empty(),
            "{raw}"
        );
    }
    Ok(())
}

#[test]
fn selected_presence_preserves_explicit_empty_markers_and_owner_counts() -> Result<(), Error> {
    let rule = json!({"cardinality":"array","fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","required":false,"cases":{"A":{},"AAAA":{}}},"presence":{"cases":["A"],"empty_array":true,"empty_marker":"user.id","max_occurrences":1}});
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{"dns.answers":rule,"user.id":{"cardinality":"scalar","allowed_values":["empty"]}},"any_of":[["dns.answers"]]}))?)?;
    for (value, marker, accepted) in [
        (json!([]), false, true),
        (json!([{"type":"AAAA"}]), false, false),
        (json!([{"type":"AAAA"}]), true, true),
        (json!([{"type":"A"}]), false, true),
        (json!([{"type":"A"}]), true, false),
        (json!([{"type":"A"},{"type":"A"}]), false, false),
    ] {
        let mut event = json!({"dns":{"answers":value}});
        if marker {
            event["user"] = json!({"id":"empty"});
        }
        let raw = serde_json::to_vec(&event)?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&raw)?).is_empty(),
            accepted,
            "{event}"
        );
    }
    for event in [json!({}), json!({"user":{"id":"empty"}})] {
        assert!(
            !plan
                .validate(&RawDocument::parse(&serde_json::to_vec(&event)?)?)
                .is_empty()
        );
    }
    Ok(())
}

#[test]
fn conditional_requirements_inherit_occurrence_selection() -> Result<(), Error> {
    let fields = json!({"dns.answers":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"A":{},"AAAA":{}}},"presence":{"cases":["A"]}},"trace.id":{"cardinality":"scalar"}});
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":fields,"if_present":{"trace.id":{"fields":{"dns.answers":{"required":true,"cardinality":"array"}}},"dns.answers":{"fields":{"trace.id":{"required":true,"cardinality":"scalar"}}}}}))?)?;
    for (event, accepted) in [
        (json!({"dns":{"answers":[{"type":"AAAA"}]}}), true),
        (json!({"dns":{"answers":[{"type":"A"}]}}), false),
        (
            json!({"trace":{"id":"t"},"dns":{"answers":[{"type":"AAAA"}]}}),
            false,
        ),
        (
            json!({"trace":{"id":"t"},"dns":{"answers":[{"type":"A"}]}}),
            true,
        ),
    ] {
        assert_eq!(
            plan.validate(&RawDocument::parse(&serde_json::to_vec(&event)?)?)
                .is_empty(),
            accepted,
            "{event}"
        );
    }
    Ok(())
}

#[test]
fn native_keyword_dictionaries_check_each_value_without_inventing_fields() -> Result<(), Error> {
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{"labels":{"required":true,"dictionary_values":"string"}}}))?)?;
    for (labels, accepted) in [
        (json!({}), true),
        (json!({"site":"paris","roles":["a","b"],"empty":[]}), true),
        (json!({"site":1}), false),
        (json!({"site":{"name":"paris"}}), false),
        (json!({"site":["a",1]}), false),
        (json!([]), false),
    ] {
        let raw = serde_json::to_vec(&json!({"labels":labels}))?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&raw)?).is_empty(),
            accepted,
            "{labels}"
        );
    }
    for (path, rule) in [
        ("user", json!({"dictionary_values":"string"})),
        ("labels", json!({"dictionary_values":"number"})),
        (
            "labels",
            json!({"dictionary_values":"string","cardinality":"array"}),
        ),
        (
            "labels",
            json!({"dictionary_values":"string","fields":{"site":{}}}),
        ),
    ] {
        assert!(
            compiler()?
                .compile(schema(json!({"format_version":1,"fields":{path:rule}}))?)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn flattened_keys_are_values_of_existing_native_flattened_parents() -> Result<(), Error> {
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{"log.syslog.structured_data":{"required":true,"fields":{"origin":{"flattened_value":"string","cardinality":"scalar","required":true}}}}}))?)?;
    for (value, accepted) in [
        (json!({"origin":"vmware","unrelated":42}), true),
        (json!({"origin":1}), false),
        (json!({}), false),
        (json!([]), false),
    ] {
        let raw = serde_json::to_vec(&json!({"log":{"syslog":{"structured_data":value}}}))?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&raw)?).is_empty(),
            accepted,
            "{value}"
        );
    }
    for path in [
        "user.name",
        "labels.foo",
        "log.syslog.structured_data.foo.bar",
    ] {
        assert!(
            compiler()?
                .compile(schema(
                    json!({"format_version":1,"fields":{path:{"flattened_value":"string"}}})
                )?)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn raw_slots_keep_explicit_policy_and_opaque_json_is_one_value() -> Result<(), Error> {
    for (path, raw_type, good, bad) in [
        (
            "entity.raw.uid_numeric",
            "long",
            "9007199254740993.0",
            "9223372036854775808",
        ),
        ("entity.raw.uid", "keyword", r#""source-id""#, "1"),
        (
            "entity.target.raw.payload",
            "object",
            r#"{"source":1}"#,
            "[]",
        ),
        (
            "entity.raw.evidence",
            "json",
            "[1e400,null,{\"x\":true}]",
            "",
        ),
    ] {
        let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{path:{"raw_type":raw_type,"cardinality":"scalar","required":true}}}))?)?;
        for (token, accepted) in [(good, true), (bad, false)] {
            if token.is_empty() {
                continue;
            }
            let mut raw = token.to_string();
            for segment in path.rsplit('.') {
                raw = format!("{{{}:{raw}}}", serde_json::to_string(segment)?);
            }
            assert_eq!(
                plan.validate(&RawDocument::parse(raw.as_bytes())?)
                    .is_empty(),
                accepted,
                "{raw}"
            );
        }
    }
    for (path, kind) in [
        ("user.name", "keyword"),
        ("entity.raw.arbitrary", "json"),
        ("entity.target.raw.arbitrary", "keyword"),
        ("entity.raw.uid", "long"),
        ("entity.target.raw.child.nested", "json"),
    ] {
        assert!(compiler()?.compile(schema(json!({"format_version":1,"fields":{path:{"raw_type":kind,"cardinality":"scalar"}}}))?).is_err(),"{path}");
    }
    assert!(
        compiler()?
            .compile(schema(
                json!({"format_version":1,"fields":{"entity.raw.evidence":{"raw_type":"json"}}})
            )?)
            .is_err()
    );
    Ok(())
}

#[test]
fn source_owned_keys_cannot_be_reinterpreted_as_native_selectors() -> Result<(), Error> {
    for (path, rule) in [
        (
            "entity.raw.uid",
            json!({"raw_type":"keyword","cardinality":"scalar"}),
        ),
        (
            "log.syslog.structured_data.origin",
            json!({"flattened_value":"string","cardinality":"scalar"}),
        ),
    ] {
        for extra in [
            json!({"variant":{"field":path,"cases":{"a":{}}}}),
            json!({"dependent_values":[{"field":path,"equals":"a","any_of":[["trace.id"]]}]}),
        ] {
            let mut input = json!({"format_version":1,"fields":{path:rule,"trace.id":{"cardinality":"scalar"}}});
            input
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("test fixture".into()))?
                .extend(
                    extra
                        .as_object()
                        .ok_or_else(|| Error::Invalid("test fixture".into()))?
                        .clone(),
                );
            assert!(
                compiler()?.compile(schema(input)?).is_err(),
                "{path}: {extra}"
            );
        }
    }
    Ok(())
}

#[test]
fn value_dependencies_require_selected_source_occurrence_before_triggering() -> Result<(), Error> {
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{"dns.answers":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"A":{},"AAAA":{}}},"presence":{"cases":["A"]}},"trace.id":{"cardinality":"scalar"}},"dependent_values":[{"field":"dns.answers","contains":{"field":"type","equals":"AAAA"},"any_of":[["trace.id"]]}]}))?)?;
    for (answers, accepted) in [
        (json!([{"type":"AAAA"}]), true),
        (json!([{"type":"A"}]), true),
        (json!([{"type":"A"},{"type":"AAAA"}]), false),
    ] {
        let raw = serde_json::to_vec(&json!({"dns":{"answers":answers}}))?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&raw)?).is_empty(),
            accepted,
            "{answers}"
        );
    }
    Ok(())
}

#[test]
fn native_flattened_field_can_be_refined_by_value_variant_without_new_structure()
-> Result<(), Error> {
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{"event.outcome":{"cardinality":"scalar"},"log.syslog.structured_data":{"cardinality":"scalar"}},"value_variants":[{"field":"event.outcome","cases":{"success":{"fields":{"log.syslog.structured_data":{"cardinality":"scalar","required":true}}}}}]}))?)?;
    for (event, accepted) in [
        (
            json!({"event":{"outcome":"success"},"log":{"syslog":{"structured_data":{}}}}),
            true,
        ),
        (json!({"event":{"outcome":"success"}}), false),
    ] {
        assert_eq!(
            plan.validate(&RawDocument::parse(&serde_json::to_vec(&event)?)?)
                .is_empty(),
            accepted
        );
    }
    Ok(())
}

#[test]
fn conditional_nested_presence_allows_native_object_but_value_routes_require_plain_scalars()
-> Result<(), Error> {
    let common = json!({"user":{"fields":{"name":{"cardinality":"scalar"}}},"trace.id":{"cardinality":"scalar"}});
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":common,"if_present":{"user.name":{"fields":{"trace.id":{"cardinality":"scalar","required":true}}}}}))?)?;
    assert!(
        !plan
            .validate(&RawDocument::parse(br#"{"user":{"name":"a"}}"#)?)
            .is_empty()
    );
    assert!(plan.validate(&RawDocument::parse(br#"{}"#)?).is_empty());
    assert!(compiler()?.compile(schema(json!({"format_version":1,"fields":common,"dependent_any_of":{"user.name":[["trace.id"]]}}))?).is_err());
    Ok(())
}

#[test]
fn nested_value_routes_refuse_conditional_parents() -> Result<(), Error> {
    let input = json!({"format_version":1,"fields":{"threat.indicator":{"cardinality":"array","fields":{"file":{"cardinality":"scalar","fields":{"name":{"cardinality":"scalar"},"type":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"file":{}}}}}},"trace.id":{"cardinality":"scalar"}},"dependent_values":[{"field":"threat.indicator","contains":{"field":"file.name","equals":"x"},"any_of":[["trace.id"]]}]});
    assert!(compiler()?.compile(schema(input)?).is_err());
    Ok(())
}

#[test]
fn json_text_checks_syntax_without_rounding_or_materializing_inner_values() -> Result<(), Error> {
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"}},"record_json_text":{"payload":{"source":"message"}}}))?)?;
    for (text, accepted) in [
        ("{}", true),
        ("[1e400,null]", true),
        (r#"{"x":1,"x":2}"#, true),
        (r#""\ud800""#, true),
        ("{} {}", false),
        ("[1,]", false),
        (" ", false),
        ("not json", false),
    ] {
        let raw = serde_json::to_vec(&json!({"message":text}))?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&raw)?).is_empty(),
            accepted,
            "{text}"
        );
    }
    Ok(())
}

#[test]
fn json_text_selects_declared_per_item_variants_and_top_level_source_cases() -> Result<(), Error> {
    let plan=compiler()?.compile(schema(json!({"format_version":1,"fields":{"dns.answers":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"TXT":{"fields":{"data":{"cardinality":"scalar"}}},"AAAA":{}}}}},"record_json_text":{"txt":{"source":{"root":"dns.answers","variant":"TXT","descend":[{"field":"data"}]}}}}))?)?;
    for (answers, accepted) in [
        (
            json!([{"type":"TXT","data":"{}"},{"type":"AAAA","data":"not json"}]),
            true,
        ),
        (json!([{"type":"TXT","data":"not json"}]), false),
    ] {
        let raw = serde_json::to_vec(&json!({"dns":{"answers":answers}}))?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&raw)?).is_empty(),
            accepted,
            "{answers}"
        );
    }
    let input = json!({"format_version":1,"fields":{"event.outcome":{"cardinality":"scalar"}},"variant":{"field":"event.outcome","cases":{"success":{"fields":{"message":{"cardinality":"scalar"}}},"failure":{}}},"record_json_text":{"payload":{"source":"message"}}});
    let plan = compiler()?.compile(schema(input)?)?;
    for (outcome, accepted) in [("success", false), ("failure", true)] {
        let raw = serde_json::to_vec(&json!({"event":{"outcome":outcome},"message":"not json"}))?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&raw)?).is_empty(),
            accepted,
            "{outcome}"
        );
    }
    Ok(())
}

#[test]
fn source_routes_have_explicit_compilation_branch_budget() -> Result<(), Error> {
    for size in [4096, 4097] {
        let names: Vec<_> = (0..size).map(|i| format!("case{i}")).collect();
        let cases: serde_json::Map<String, Value> =
            names.iter().map(|name| (name.clone(), json!({}))).collect();
        let input = json!({"format_version":1,"fields":{"dns.answers":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"},"data":{"cardinality":"scalar"}},"variant":{"field":"type","cases":cases}}},"record_json_text":{"payload":{"source":{"root":"dns.answers","variant":{"cases":names},"descend":[{"field":"data"}]}}}});
        let result = compiler()?.compile(schema(input)?);
        if size == 4096 {
            assert!(result.is_ok(), "the budget boundary must remain usable");
        } else {
            assert!(
                result
                    .as_ref()
                    .is_err_and(|e| e.to_string().contains("budget")),
                "route expansion exceeded its explicit budget"
            );
        }
    }
    Ok(())
}

fn environment_compiler() -> Result<SchemaCompiler, Error> {
    use ecspect_core::model::definitions::ObjectDef;
    let object: ObjectDef = serde_json::from_value(json!({
        "name":"process_environment_metadata","instantiated_as":"environment","roles":["target"],
        "fields":[{"path":"process.ecspect.environment.native_name_equals_count","type":"long"}]
    }))?;
    SchemaCompiler::new(BTreeMap::from([(object.name.clone(), object)]))
}
fn environment_schema() -> Value {
    json!({"format_version":1,"fields":{"process":{"cardinality":"array","fields":{
        "env_vars":{"cardinality":"array"},"ecspect.environment.native_name_equals_count":{"cardinality":"array"}
    }}},"record_environment_bindings":{"native":{"owner":"process","values":"env_vars","counts":"ecspect.environment.native_name_equals_count"}}})
}
fn environment_owner(values: Value, counts: Value) -> Value {
    json!({"env_vars":values,"ecspect":{"environment":{"native_name_equals_count":counts}}})
}
#[test]
fn environment_bindings_preserve_separator_ordinals_in_each_owner() -> Result<(), Error> {
    let plan = environment_compiler()?.compile(schema(environment_schema())?)?;
    for (values, counts, accepted) in [
        (
            json!(["=C:=C:\\work", "A=B=C", "é=值", "="]),
            json!([1, 0, 0, 0]),
            true,
        ),
        (json!(["A=B=C", "A=B=C"]), json!([0, 1]), true),
        (json!([]), json!([]), true),
        (json!(["A=B"]), json!([1]), false),
        (json!(["A=B"]), json!([-1]), false),
        (json!(["A=B=C"]), json!([0.5]), false),
        (json!(["A=B=C"]), json!([1.0]), true),
        (json!(["no separator"]), json!([0]), false),
        (json!(["A=B"]), json!([]), false),
        (json!([]), json!([0]), false),
    ] {
        let event = json!({"process":[environment_owner(values,counts)]});
        let bytes = serde_json::to_vec(&event)?;
        assert_eq!(
            plan.validate(&RawDocument::parse(&bytes)?).is_empty(),
            accepted,
            "{event}"
        );
    }
    for (event, accepted) in [
        (json!({"process":[{"env_vars":["A=B"]}]}), true),
        (
            json!({"process":[{"env_vars":["A=B"]},{"ecspect":{"environment":{"native_name_equals_count":[0]}}}]}),
            false,
        ),
    ] {
        assert_eq!(
            plan.validate(&RawDocument::parse(&serde_json::to_vec(&event)?)?)
                .is_empty(),
            accepted,
            "{event}"
        );
    }
    Ok(())
}
#[test]
fn environment_bindings_respect_owner_and_record_selections() -> Result<(), Error> {
    let compiler = environment_compiler()?;
    let mut input = environment_schema();
    input["fields"]["process"]["fields"]["name"] = json!({"cardinality":"scalar"});
    input["fields"]["process"]["variant"] =
        json!({"field":"name","cases":{"capture":{},"skip":{}}});
    input["record_environment_bindings"]["native"]["owner"] =
        json!({"root":"process","variant":"capture"});
    let plan = compiler.compile(schema(input)?)?;
    for (name, accepted) in [("capture", false), ("skip", true)] {
        let mut owner = environment_owner(json!(["A=B"]), json!([99]));
        owner["name"] = json!(name);
        assert_eq!(
            plan.validate(&RawDocument::parse(&serde_json::to_vec(
                &json!({"process":[owner]})
            )?)?)
            .is_empty(),
            accepted
        );
    }
    let mut input = environment_schema();
    let process = input["fields"]["process"].take();
    input["fields"] = json!({"event.outcome":{"cardinality":"scalar"},"process":{"cardinality":"array","fields":{"name":{"cardinality":"scalar"}}}});
    input["variant"] = json!({"field":"event.outcome","cases":{"success":{"fields":{"process":process}},"failure":{}}});
    let plan = compiler.compile(schema(input)?)?;
    for (outcome, accepted) in [("success", false), ("failure", true)] {
        let event = json!({"event":{"outcome":outcome},"process":[environment_owner(json!(["A=B"]),json!([99]))]});
        assert_eq!(
            plan.validate(&RawDocument::parse(&serde_json::to_vec(&event)?)?)
                .is_empty(),
            accepted,
            "{event}"
        );
    }
    Ok(())
}

#[test]
fn environment_bindings_refuse_untyped_or_ambiguous_companions() -> Result<(), Error> {
    let compiler = environment_compiler()?;
    for change in [
        "scalar_values",
        "native_counts",
        "missing_values",
        "missing_counts",
        "wrong_kind",
        "target_options",
        "empty_name",
        "same_leaf",
        "nested_values",
    ] {
        let mut input = environment_schema();
        match change {
            "scalar_values" => {
                input["fields"]["process"]["fields"]["env_vars"]["cardinality"] = json!("scalar")
            }
            "native_counts" => {
                input["fields"]["process"]["fields"]["ecspect.environment.native_name_equals_count"]
                    ["cardinality"] = json!("native")
            }
            "missing_values" => {
                input["fields"]["process"]["fields"]
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("fixture".into()))?
                    .remove("env_vars");
            }
            "missing_counts" => {
                input["fields"]["process"]["fields"]
                    .as_object_mut()
                    .ok_or_else(|| Error::Invalid("fixture".into()))?
                    .remove("ecspect.environment.native_name_equals_count");
            }
            "wrong_kind" => {
                input["fields"]["process"]["fields"]["args"] = json!({"cardinality":"array"});
                input["record_environment_bindings"]["native"]["counts"] = json!("args");
            }
            "target_options" => {
                input["record_environment_bindings"]["native"]["owner"] =
                    json!({"root":"process","unique":true})
            }
            "empty_name" => {
                let binding = input["record_environment_bindings"]["native"].take();
                input["record_environment_bindings"] = json!({"":binding});
            }
            "same_leaf" => {
                input["record_environment_bindings"]["native"]["counts"] = json!("env_vars")
            }
            "nested_values" => {
                input["fields"]["process"]["fields"]["env_vars"]["fields"] =
                    json!({"name":{"cardinality":"scalar"}})
            }
            _ => return Err(Error::Invalid("unknown fixture".into())),
        }
        assert!(compiler.compile(schema(input)?).is_err(), "{change}");
    }
    Ok(())
}
