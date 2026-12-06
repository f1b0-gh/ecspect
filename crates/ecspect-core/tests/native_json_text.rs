use ecspect_core::{
    Error,
    model::fields::FieldSchema,
    raw_document::{Limits, RawDocument},
    validation::{SchemaCompiler, SchemaPlan},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::OnceLock};

fn compiler() -> Result<&'static SchemaCompiler, Error> {
    static COMPILER: OnceLock<Result<SchemaCompiler, Error>> = OnceLock::new();
    COMPILER
        .get_or_init(|| SchemaCompiler::new(BTreeMap::new()))
        .as_ref()
        .map_err(|error| Error::Invalid(error.to_string()))
}
fn definition() -> Value {
    json!({"format_version":1,"fields":{"message":{"cardinality":"scalar"}},
        "record_json_text":{"payload":{"source":"message"}}})
}
fn plan(mode: Option<&str>) -> Result<SchemaPlan, Error> {
    let mut value = definition();
    if let Some(mode) = mode {
        value["record_json_text"]["payload"]["mode"] = json!(mode);
    }
    compiler()?.compile(serde_json::from_value(value)?)
}
fn accepts(plan: &SchemaPlan, text: &str) -> Result<bool, Error> {
    let raw = serde_json::to_vec(&json!({"message":text}))?;
    let document = RawDocument::parse_with_limits(
        &raw,
        Limits {
            max_bytes: 2 * 1_048_576,
            ..Limits::default()
        },
    )?;
    Ok(plan.validate(&document).is_empty())
}

#[test]
fn object_mode_accepts_exact_objects_and_rejects_other_roots() -> Result<(), Error> {
    let plan = plan(Some("object_exact"))?;
    for (text, accepted) in [
        ("{}", true),
        (
            r#"{"a.b":{"x":null},"a":{"b":false},"list":[{"n":9007199254740993},{"n":9007199254740992.1}],"large":1e400}"#,
            true,
        ),
        ("null", false),
        ("[]", false),
        ("[{}]", false),
        ("true", false),
        ("42", false),
        (r#""{}""#, false),
        ("{} {}", false),
        ("{broken", false),
    ] {
        assert_eq!(accepts(&plan, text)?, accepted, "{text}");
    }
    Ok(())
}

#[test]
fn object_mode_refuses_duplicate_keys_and_unbounded_inner_trees() -> Result<(), Error> {
    let plan = plan(Some("object_exact"))?;
    for text in [
        r#"{"x":1,"x":2}"#,
        r#"{"x":1,"\u0078":1}"#,
        r#"{"list":[{"x":1,"x":1}]}"#,
        r#"{"x":"\ud800"}"#,
    ] {
        assert!(!accepts(&plan, text)?, "{text}");
    }
    for (depth, accepted) in [(64, true), (65, false)] {
        let text = format!("{}0{}", "{\"x\":".repeat(depth), "}".repeat(depth));
        assert_eq!(accepts(&plan, &text)?, accepted, "depth={depth}");
    }
    for (items, accepted) in [(65_534, true), (65_535, false)] {
        // One object and one array plus the literal values: 65536 nodes at the boundary.
        let text = format!("{{\"items\":[{}0]}}", "0,".repeat(items - 1));
        assert_eq!(accepts(&plan, &text)?, accepted, "items={items}");
    }
    for (bytes, accepted) in [(1_048_576, true), (1_048_577, false)] {
        let text = format!("{{}}{}", " ".repeat(bytes - 2));
        assert_eq!(accepts(&plan, &text)?, accepted, "bytes={bytes}");
    }
    Ok(())
}

#[test]
fn object_mode_keeps_occurrence_paths_and_conditional_selection() -> Result<(), Error> {
    let schema: FieldSchema = serde_json::from_value(json!({
        "format_version":1,
        "fields":{"dns.answers":{"cardinality":"array", "fields":{"type":{"cardinality":"scalar"}},
            "variant":{"field":"type","cases":{"TXT":{"fields":{"data":{"cardinality":"scalar"}}},"AAAA":{}}}}},
        "record_json_text":{"payload":{"mode":"object_exact","source":{"root":"dns.answers","variant":"TXT","descend":[{"field":"data"}]}}}
    }))?;
    let plan = compiler()?.compile(schema)?;
    let raw = serde_json::to_vec(&json!({"dns":{"answers":[
        {"type":"TXT","data":"{}"},
        {"type":"TXT","data":"[]"},
        {"type":"AAAA","data":"not json"}
    ]}}))?;
    let diagnostics = plan.validate(&RawDocument::parse(&raw)?);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, "json_text");
    assert_eq!(diagnostics[0].path, "/dns/answers/1/data");
    Ok(())
}

#[test]
fn syntax_mode_remains_syntax_only_and_unknown_modes_fail_closed() -> Result<(), Error> {
    let syntax = plan(Some("syntax"))?;
    for (text, accepted) in [
        ("{}", true),
        ("[1e400,null]", true),
        (r#"{"x":1,"x":2}"#, true),
        (r#""\ud800""#, true),
        ("{} {}", false),
    ] {
        assert_eq!(accepts(&syntax, text)?, accepted, "{text}");
    }
    for mode in [
        Value::Null,
        json!("unknown"),
        json!(true),
        json!(["object_exact"]),
    ] {
        let mut value = definition();
        value["record_json_text"]["payload"]["mode"] = mode;
        assert!(serde_json::from_value::<FieldSchema>(value).is_err());
    }
    Ok(())
}

#[test]
fn absent_mode_keeps_existing_syntax_only_behavior() -> Result<(), Error> {
    let legacy = plan(None)?;
    for (text, accepted) in [
        ("{}", true),
        ("[1e400,null]", true),
        (r#"{"x":1,"x":2}"#, true),
        (r#""\ud800""#, true),
        ("{} {}", false),
    ] {
        assert_eq!(accepts(&legacy, text)?, accepted, "{text}");
    }
    Ok(())
}
