use super::*;
use serde_json::{Value, json};
use std::sync::OnceLock;

fn compiler() -> Result<&'static SchemaCompiler, Error> {
    static COMPILER: OnceLock<Result<SchemaCompiler, Error>> = OnceLock::new();
    COMPILER
        .get_or_init(|| SchemaCompiler::new(BTreeMap::new()))
        .as_ref()
        .map_err(|e| Error::Invalid(e.to_string()))
}
fn run(
    name: &str,
    declaration: Value,
    cases: &[(&str, bool, bool)],
    native: &[&str],
) -> Result<(), Error> {
    let plan = compiler()?.compile(serde_json::from_value(declaration)?)?;
    let schema = plan.export_json_schema()?;
    assert_eq!(schema, plan.export_json_schema()?);
    let parsed: Value = serde_json::from_str(&schema)?;
    assert_eq!(
        parsed["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    let checks = parsed["x-ecspect-native-checks"]
        .as_array()
        .ok_or_else(|| Error::Invalid("native checks must be explicit".into()))?;
    for name in native {
        assert!(checks.iter().any(|c| c["check"] == *name), "{name}");
    }
    if native.is_empty() {
        assert!(checks.is_empty(), "{checks:?}");
    }
    for (input, expected, _) in cases {
        assert_eq!(
            plan.validate(&RawDocument::parse(input.as_bytes())?)
                .is_empty(),
            *expected,
            "{name}: {input}"
        );
    }
    if let Some(root) = std::env::var_os("ECSPECT_SCHEMA_FIXTURES") {
        let root = std::path::PathBuf::from(root);
        std::fs::create_dir_all(&root)?;
        let cases: Vec<_> = cases
            .iter()
            .map(|(input, native, schema)| json!({"input":input,"native":native,"schema":schema}))
            .collect();
        std::fs::write(
            root.join(format!("{name}.json")),
            format!(
                "{{\"schema\":{schema},\"cases\":{}}}\n",
                serde_json::to_string(&cases)?
            ),
        )?;
    }
    Ok(())
}
#[test]
fn exact_integer_bounds_and_required_paths() -> Result<(), Error> {
    run(
        "integer",
        json!({"format_version":1,"fields":{"process.pid":{"required":true,"cardinality":"scalar","minimum":0}}}),
        &[
            (r#"{"process":{"pid":9007199254740993}}"#, true, true),
            (r#"{"process":{"pid":9223372036854775807.0}}"#, true, true),
            (r#"{"process":{"pid":9223372036854775808}}"#, false, false),
            (r#"{"process":{"pid":9007199254740993.1}}"#, false, false),
            (r#"{"process":{"pid":-1}}"#, false, false),
            (r#"{"process":{"pid":true}}"#, false, false),
            (r#"{"process":{"pid":[1]}}"#, false, false),
            (r#"{"process":null}"#, false, false),
            ("{}", false, false),
        ],
        &[],
    )
}
#[test]
fn scalar_or_array_vocabulary_contains_and_unicode_lengths() -> Result<(), Error> {
    run(
        "vocabulary",
        json!({"format_version":1,"fields":{"user.name":{"required":true,"allowed_values":["é","ab"],"contains_any":["é"],"min_length":1,"max_length":2,"min_items":1,"max_items":2}}}),
        &[
            (r#"{"user":{"name":"é"}}"#, true, true),
            (r#"{"user":{"name":["ab","é"]}}"#, true, true),
            (r#"{"user":{"name":"ab"}}"#, false, false),
            (r#"{"user":{"name":[]}}"#, false, false),
            (r#"{"user":{"name":["é","é","é"]}}"#, false, false),
            (r#"{"user":{"name":[null]}}"#, false, false),
            (r#"{"user":{"name":"other"}}"#, false, false),
        ],
        &[],
    )
}
#[test]
fn array_object_fields_keep_independent_owners() -> Result<(), Error> {
    run(
        "owners",
        json!({"format_version":1,"fields":{"dns.answers":{"required":true,"cardinality":"array","min_items":1,"fields":{"name":{"cardinality":"scalar","min_length":1},"data":{"cardinality":"scalar"}},"any_of":[["name","data"]]}}}),
        &[
            (
                r#"{"dns":{"answers":[{"name":"a","data":"b"}]}}"#,
                true,
                true,
            ),
            (
                r#"{"dns":{"answers":[{"name":"a"},{"data":"b"}]}}"#,
                false,
                false,
            ),
            (r#"{"dns":{"answers":[]}}"#, false, false),
            (
                r#"{"dns":{"answers":[{"name":"","data":"b"}]}}"#,
                false,
                false,
            ),
            (
                r#"{"dns":{"answers":{"name":"a","data":"b"}}}"#,
                false,
                false,
            ),
        ],
        &[],
    )
}
#[test]
fn dictionary_and_opaque_json_preserve_literal_keys_and_null() -> Result<(), Error> {
    run(
        "boundaries",
        json!({"format_version":1,"fields":{"labels":{"required":true,"dictionary_values":"string"},"entity.raw.evidence":{"raw_type":"json","required":true,"cardinality":"scalar"}}}),
        &[
            (
                r#"{"labels":{"a.b":"x","list":["a","b"]},"entity":{"raw":{"evidence":[1e400,null,{"a.b":true}]}}}"#,
                true,
                true,
            ),
            (
                r#"{"labels":{},"entity":{"raw":{"evidence":null}}}"#,
                true,
                true,
            ),
            (
                r#"{"labels":{"a.b":12},"entity":{"raw":{"evidence":null}}}"#,
                false,
                false,
            ),
            (
                r#"{"labels":{"list":["a",null]},"entity":{"raw":{"evidence":null}}}"#,
                false,
                false,
            ),
            (r#"{"labels":{},"entity":{"raw":{}}}"#, false, false),
        ],
        &[],
    )
}
#[test]
fn presence_alternatives_dependencies_and_refinements() -> Result<(), Error> {
    run(
        "groups",
        json!({"format_version":1,"fields":{"user.name":{"cardinality":"scalar"},"user.id":{"cardinality":"scalar"},"process.pid":{"cardinality":"scalar"}},"one_of":[["user.name"],["user.id"]],"not_together":[["user.name","process.pid"]],"dependent_any_of":{"process.pid":[["user.id"]]},"if_present":{"process.pid":{"fields":{"user.id":{"min_length":2}}}}}),
        &[
            (r#"{"user":{"name":"a"}}"#, true, true),
            (r#"{"user":{"id":"ab"},"process":{"pid":1}}"#, true, true),
            (r#"{"user":{"id":"a"},"process":{"pid":1}}"#, false, false),
            (r#"{"user":{"name":"a","id":"b"}}"#, false, false),
            (r#"{"user":{"name":"a"},"process":{"pid":1}}"#, false, false),
            (r#"{"process":{"pid":1}}"#, false, false),
            ("{}", false, false),
            (r#"{"user":{"id":null}}"#, false, false),
        ],
        &[],
    )
}
#[test]
fn dates_ip_and_lexical_remainders_are_explicit() -> Result<(), Error> {
    run(
        "native_checks",
        json!({"format_version":1,"fields":{"@timestamp":{"required":true,"cardinality":"scalar","date_encoding":"epoch_millis"},"event.created":{"required":true,"date_pair":true},"source.ip":{"required":true,"cardinality":"scalar"},"user.id":{"required":true,"cardinality":"scalar","lexical":"uuid"}}}),
        &[
            (
                r#"{"@timestamp":0,"event":{"created":[0,"1970-01-01T00:00:00Z"]},"source":{"ip":"::1"},"user":{"id":"12345678-abcd-ABCD-1234-0123456789ab"}}"#,
                true,
                true,
            ),
            (
                r#"{"@timestamp":"1970-01-01T00:00:00Z","event":{"created":0},"source":{"ip":"::1"},"user":{"id":"12345678-abcd-ABCD-1234-0123456789ab"}}"#,
                false,
                false,
            ),
            (
                r#"{"@timestamp":0,"event":{"created":[0,"bad"]},"source":{"ip":"invalid"},"user":{"id":"bad"}}"#,
                false,
                true,
            ),
            (
                r#"{"@timestamp":0,"event":{"created":[0,0]},"source":{"ip":"::1"},"user":{"id":"bad"}}"#,
                false,
                false,
            ),
        ],
        &["date_text", "ip", "lexical"],
    )
}
#[test]
fn tuple_slots_keep_position_and_common_constraints() -> Result<(), Error> {
    run(
        "tuple",
        json!({"format_version":1,"fields":{"user.id":{"required":true,"cardinality":"array","keyword_tuple":["string",{"allowed_values":["a","b"]}],"min_length":1}}}),
        &[
            (r#"{"user":{"id":["x","a"]}}"#, true, true),
            (r#"{"user":{"id":["x","c"]}}"#, false, false),
            (r#"{"user":{"id":["","a"]}}"#, false, false),
            (r#"{"user":{"id":["x"]}}"#, false, false),
            (r#"{"user":{"id":["x","a","extra"]}}"#, false, false),
            (r#"{"user":{"id":["x",1]}}"#, false, false),
        ],
        &[],
    )
}
#[test]
fn optional_variants_intersect_common_rules_and_distinguish_missing_tags() -> Result<(), Error> {
    run(
        "optional_variant",
        json!({"format_version":1,"fields":{"user.name":{"cardinality":"scalar"},"user.id":{"cardinality":"scalar","min_length":2}},"variant":{"field":"user.name","required":false,"cases":{"a":{"fields":{"user.id":{"required":true,"cardinality":"scalar","min_length":1}}},"b":{"forbidden":["user.id"]}},"untagged":{"fields":{"message":{"required":true,"cardinality":"scalar"}}}}}),
        &[
            (r#"{"user":{"name":"a","id":"ab"}}"#, true, true),
            (r#"{"user":{"name":"a","id":"a"}}"#, false, false),
            (r#"{"user":{"name":"a"}}"#, false, false),
            (r#"{"user":{"name":"b"}}"#, true, true),
            (r#"{"user":{"name":"b","id":"ab"}}"#, false, false),
            (r#"{"message":"untagged"}"#, true, true),
            (
                r#"{"user":{"name":null},"message":"untagged"}"#,
                false,
                false,
            ),
            (
                r#"{"user":{"name":"unknown"},"message":"untagged"}"#,
                false,
                false,
            ),
            (r#"{"user":null,"message":"untagged"}"#, false, false),
            ("{}", false, false),
        ],
        &[],
    )
}
#[test]
fn nested_required_variants_select_their_own_body() -> Result<(), Error> {
    run(
        "nested_variant",
        json!({"format_version":1,"fields":{"user.name":{"cardinality":"scalar"}},"variant":{"field":"user.name","required":true,"cases":{"a":{"fields":{"process.name":{"cardinality":"scalar"}},"variant":{"field":"process.name","required":true,"cases":{"x":{"fields":{"process.pid":{"cardinality":"scalar","required":true,"minimum":1}}}}}},"b":{}}}}),
        &[
            (
                r#"{"user":{"name":"a"},"process":{"name":"x","pid":1}}"#,
                true,
                true,
            ),
            (
                r#"{"user":{"name":"a"},"process":{"name":"x","pid":0}}"#,
                false,
                false,
            ),
            (
                r#"{"user":{"name":"a"},"process":{"name":"y","pid":1}}"#,
                false,
                false,
            ),
            (r#"{"user":{"name":"a"}}"#, false, false),
            (r#"{"user":{"name":"b"}}"#, true, true),
            (r#"{"process":{"name":"x","pid":1}}"#, false, false),
            (r#"{"user":{"name":null}}"#, false, false),
        ],
        &[],
    )
}
#[test]
fn value_variants_preserve_refinements_and_forbidden_fields() -> Result<(), Error> {
    run(
        "value_variant",
        json!({"format_version":1,"fields":{"event.outcome":{"cardinality":"scalar"},"user.name":{"cardinality":"scalar","min_length":1},"trace.id":{"cardinality":"scalar"}},"value_variants":[{"field":"event.outcome","required":false,"cases":{"success":{"fields":{"user.name":{"required":true,"cardinality":"scalar","min_length":3}}},"failure":{"forbidden":["trace.id"]}}}]}),
        &[
            ("{}", true, true),
            (
                r#"{"event":{"outcome":"success"},"user":{"name":"alice"}}"#,
                true,
                true,
            ),
            (
                r#"{"event":{"outcome":"success"},"user":{"name":"al"}}"#,
                false,
                false,
            ),
            (
                r#"{"event":{"outcome":"failure"},"trace":{"id":"t"}}"#,
                false,
                false,
            ),
            (r#"{"event":{"outcome":"unknown"}}"#, false, false),
            (r#"{"user":{"name":""}}"#, false, false),
        ],
        &[],
    )
}
#[test]
fn occurrence_counts_apply_to_arrays_and_single_objects() -> Result<(), Error> {
    for cardinality in ["array", "scalar_or_array"] {
        run(
            &format!("counts_{cardinality}"),
            json!({"format_version":1,"fields":{"dns.question":{"cardinality":cardinality,"required":true,"fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","required":false,"cases":{"A":{},"AAAA":{}}},"variant_counts":{"A":{"min":1,"max":1},"AAAA":{"max":0}}}}}),
            &[
                (r#"{"dns":{"question":[{"type":"A"}]}}"#, true, true),
                (r#"{"dns":{"question":[{"type":"A"},{}]}}"#, true, true),
                (
                    r#"{"dns":{"question":[{"type":"A"},{"type":"AAAA"}]}}"#,
                    false,
                    false,
                ),
                (
                    r#"{"dns":{"question":[{"type":"A"},{"type":"A"}]}}"#,
                    false,
                    false,
                ),
                (r#"{"dns":{"question":[]}}"#, false, false),
                (
                    r#"{"dns":{"question":{"type":"A"}}}"#,
                    cardinality == "scalar_or_array",
                    cardinality == "scalar_or_array",
                ),
                (r#"{"dns":{"question":{}}}"#, false, false),
            ],
            &[],
        )?;
    }
    Ok(())
}
#[test]
fn selected_presence_markers_require_zero_selected_owners() -> Result<(), Error> {
    run(
        "presence_markers",
        json!({"format_version":1,"fields":{"dns.answers":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","required":false,"cases":{"A":{},"AAAA":{}}},"presence":{"cases":["A"],"empty_array":true,"empty_marker":"user.id","max_occurrences":1}},"user.id":{"cardinality":"scalar","allowed_values":["empty"]}},"any_of":[["dns.answers"]]}),
        &[
            (r#"{"dns":{"answers":[]}}"#, true, true),
            (r#"{"dns":{"answers":[{"type":"AAAA"}]}}"#, false, false),
            (
                r#"{"dns":{"answers":[{"type":"AAAA"}]},"user":{"id":"empty"}}"#,
                true,
                true,
            ),
            (r#"{"dns":{"answers":[{"type":"A"}]}}"#, true, true),
            (
                r#"{"dns":{"answers":[{"type":"A"}]},"user":{"id":"empty"}}"#,
                false,
                false,
            ),
            (
                r#"{"dns":{"answers":[{"type":"A"},{"type":"A"}]}}"#,
                false,
                false,
            ),
            (r#"{"user":{"id":"empty"}}"#, false, false),
            (
                r#"{"dns":{"answers":null},"user":{"id":"empty"}}"#,
                false,
                false,
            ),
            (
                r#"{"dns":{"answers":[{}]},"user":{"id":"other"}}"#,
                false,
                false,
            ),
            ("{}", false, false),
        ],
        &[],
    )
}
#[test]
fn required_untagged_presence_checks_scalars_and_collections() -> Result<(), Error> {
    run(
        "untagged_presence",
        json!({"format_version":1,"fields":{"dns.question":{"required":true,"cardinality":"scalar_or_array","fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","required":false,"cases":{"A":{}}},"presence":{"untagged":true,"max_occurrences":1}}}}),
        &[
            (r#"{"dns":{"question":{}}}"#, true, true),
            (r#"{"dns":{"question":[{}, {"type":"A"}]}}"#, true, true),
            (r#"{"dns":{"question":[{},{}]}}"#, false, false),
            (r#"{"dns":{"question":{"type":"A"}}}"#, false, false),
            (r#"{"dns":{"question":[]}}"#, false, false),
            (r#"{"dns":{"question":{"type":null}}}"#, false, false),
            ("{}", false, false),
        ],
        &[],
    )
}
#[test]
fn conditional_requirements_keep_inherited_presence_selection() -> Result<(), Error> {
    run(
        "presence_conditions",
        json!({"format_version":1,"fields":{"dns.answers":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"A":{},"AAAA":{}}},"presence":{"cases":["A"]}},"trace.id":{"cardinality":"scalar"}},"if_present":{"trace.id":{"fields":{"dns.answers":{"required":true,"cardinality":"array"}}},"dns.answers":{"fields":{"trace.id":{"required":true,"cardinality":"scalar"}}}}}),
        &[
            (r#"{"dns":{"answers":[{"type":"AAAA"}]}}"#, true, true),
            (r#"{"dns":{"answers":[{"type":"A"}]}}"#, false, false),
            (
                r#"{"dns":{"answers":[{"type":"AAAA"}]},"trace":{"id":"t"}}"#,
                false,
                false,
            ),
            (
                r#"{"dns":{"answers":[{"type":"A"}]},"trace":{"id":"t"}}"#,
                true,
                true,
            ),
            ("{}", true, true),
        ],
        &[],
    )
}
#[test]
fn value_dependencies_preserve_exact_equality_and_item_scoped_contains() -> Result<(), Error> {
    run(
        "value_dependencies",
        json!({"format_version":1,"fields":{"network.bytes":{"cardinality":"scalar"},"trace.id":{"cardinality":"scalar"},"dns.answers":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"},"data":{"cardinality":"scalar"}}},"user.id":{"cardinality":"scalar"}},"dependent_values":[{"field":"network.bytes","equals":9007199254740993_u64,"any_of":[["trace.id"]]},{"field":"dns.answers","contains":{"field":"type","equals":"A"},"any_of":[["user.id"]]}]}),
        &[
            ("{}", true, true),
            (r#"{"network":{"bytes":9007199254740992}}"#, true, true),
            (
                r#"{"network":{"bytes":9007199254740993.0},"trace":{"id":"t"}}"#,
                true,
                true,
            ),
            (r#"{"network":{"bytes":9007199254740993}}"#, false, false),
            (r#"{"dns":{"answers":[{"type":"AAAA"}]}}"#, true, true),
            (
                r#"{"dns":{"answers":[{"type":"A"}]},"user":{"id":"u"}}"#,
                true,
                true,
            ),
            (
                r#"{"dns":{"answers":[{"type":"AAAA"},{"type":"A"}]}}"#,
                false,
                false,
            ),
            (
                r#"{"dns":{"answers":[{"data":"A"},{"type":"AAAA"}]}}"#,
                true,
                true,
            ),
        ],
        &[],
    )
}
#[test]
fn matching_values_do_not_trigger_without_selected_source_presence() -> Result<(), Error> {
    run(
        "selected_value_dependency",
        json!({"format_version":1,"fields":{"dns.answers":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"A":{},"AAAA":{}}},"presence":{"cases":["A"]}},"trace.id":{"cardinality":"scalar"}},"dependent_values":[{"field":"dns.answers","contains":{"field":"type","equals":"AAAA"},"any_of":[["trace.id"]]}]}),
        &[
            (r#"{"dns":{"answers":[{"type":"AAAA"}]}}"#, true, true),
            (r#"{"dns":{"answers":[{"type":"A"}]}}"#, true, true),
            (
                r#"{"dns":{"answers":[{"type":"A"},{"type":"AAAA"}]}}"#,
                false,
                false,
            ),
            (
                r#"{"dns":{"answers":[{"type":"A"},{"type":"AAAA"}]},"trace":{"id":"t"}}"#,
                true,
                true,
            ),
            ("{}", true, true),
        ],
        &[],
    )
}
#[test]
fn nested_presence_triggers_resolve_within_the_scalar_parent() -> Result<(), Error> {
    run(
        "nested_presence",
        json!({"format_version":1,"fields":{"dns":{"cardinality":"scalar","fields":{"question":{"cardinality":"array","fields":{"type":{"cardinality":"scalar"}},"variant":{"field":"type","cases":{"A":{},"AAAA":{}}},"presence":{"cases":["A"]}}}},"trace.id":{"cardinality":"scalar"}},"if_present":{"dns.question":{"fields":{"trace.id":{"required":true,"cardinality":"scalar"}}}}}),
        &[
            (r#"{"dns":{"question":[{"type":"AAAA"}]}}"#, true, true),
            (r#"{"dns":{"question":[{"type":"A"}]}}"#, false, false),
            (
                r#"{"dns":{"question":[{"type":"A"}]},"trace":{"id":"t"}}"#,
                true,
                true,
            ),
            (r#"{"dns":null}"#, false, false),
            ("{}", true, true),
        ],
        &[],
    )
}
