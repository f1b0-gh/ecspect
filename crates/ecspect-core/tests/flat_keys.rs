use ecspect_core::{
    Error,
    raw_document::{KeyBoundary, RawDocument},
    validation::SchemaCompiler,
};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn admitted_schema_retains_structural_dictionary_flattened_and_opaque_boundaries()
-> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiler.compile(serde_json::from_value(
        json!({"format_version":1,"fields":{
            "process.parent.pid":{"cardinality":"scalar"},
            "labels":{"dictionary_values":"string","cardinality":"scalar"},
            "container.labels":{"cardinality":"scalar"},
            "entity.raw.evidence":{"raw_type":"json","cardinality":"scalar"}
        }}),
    )?)?;
    let policy = plan.flat_key_policy()?;
    assert_eq!(
        policy.boundary("process.parent"),
        Some(KeyBoundary::Structural)
    );
    assert_eq!(
        policy.boundary("process.parent.pid"),
        Some(KeyBoundary::Leaf)
    );
    assert_eq!(policy.boundary("labels"), Some(KeyBoundary::Dictionary));
    assert_eq!(
        policy.boundary("container.labels"),
        Some(KeyBoundary::Dictionary)
    );
    assert_eq!(
        policy.boundary("entity.raw.evidence"),
        Some(KeyBoundary::Opaque)
    );
    assert_eq!(policy.boundary("unselected.path"), None);
    Ok(())
}

#[test]
fn native_keyword_dictionary_is_literal_even_without_value_refinement() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiler.compile(serde_json::from_value(
        json!({"format_version":1,"fields":{"labels":{}}}),
    )?)?;
    assert_eq!(
        plan.flat_key_policy()?.boundary("labels"),
        Some(KeyBoundary::Dictionary)
    );
    Ok(())
}

#[test]
fn ambiguous_variant_refuses_only_optional_flat_policy() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiler.compile(serde_json::from_value(json!({"format_version":1,
        "fields":{"event.action":{"cardinality":"scalar"}},
        "variant":{"field":"event.action","cases":{
            "object":{"fields":{"entity.target.raw.payload":{"raw_type":"object","cardinality":"scalar"}}},
            "json":{"fields":{"entity.target.raw.payload":{"raw_type":"json","cardinality":"scalar"}}}
        }}
    }))?)?;
    let document = RawDocument::parse(
        br#"{"event":{"action":"object"},"entity":{"target":{"raw":{"payload":{}}}}}"#,
    )?;
    assert!(plan.validate(&document).is_empty());
    assert!(plan.flat_key_policy().is_err());
    assert!(plan.validate(&document).is_empty());
    Ok(())
}

#[test]
fn flattened_child_refinement_keeps_its_native_literal_parent() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for fields in [
        json!({"log.syslog.structured_data":{"fields":{"origin":{"flattened_value":"string","cardinality":"scalar"}}}}),
        json!({"log.syslog.structured_data.origin":{"flattened_value":"string","cardinality":"scalar"}}),
    ] {
        let plan = compiler.compile(serde_json::from_value(
            json!({"format_version":1,"fields":fields}),
        )?)?;
        let document =
            RawDocument::parse(br#"{"log":{"syslog":{"structured_data":{"origin":"source"}}}}"#)?;
        assert!(plan.validate(&document).is_empty());
        let policy = plan.flat_key_policy()?;
        assert_eq!(
            policy.boundary("log.syslog.structured_data"),
            Some(KeyBoundary::Dictionary)
        );
        assert_eq!(policy.boundary("log.syslog.structured_data.origin"), None);
    }
    Ok(())
}

#[test]
fn event_and_requirements_policies_include_metadata_and_all_alternatives() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let event = compiler.compile_event(serde_json::from_value(json!({
        "class":"authentication","domain":"identity",
        "compatible_event_category":["authentication"],"activities":[{"name":"logon"}],
        "schema":{"format_version":1,"fields":{"user.name":{"cardinality":"scalar"}}}
    }))?)?;
    let policy = event.flat_key_policy()?;
    for path in [
        "ecspect.class",
        "ecspect.activity",
        "event.category",
        "user.name",
    ] {
        assert_eq!(policy.boundary(path), Some(KeyBoundary::Leaf), "{path}");
    }
    let requirements = compiler.compile_requirements(serde_json::from_value(json!({
        "format_version":2,"domain":"identity",
        "fields":{"event.action":{"type":"keyword"}},
        "any_of":[{"source.ip":{"type":"ip"}},{"user.name":{"type":"keyword"}}]
    }))?)?;
    let policy = requirements.flat_key_policy()?;
    for path in ["event.action", "source.ip", "user.name"] {
        assert_eq!(policy.boundary(path), Some(KeyBoundary::Leaf), "{path}");
    }
    assert_eq!(policy.boundary("event"), Some(KeyBoundary::Structural));
    assert_eq!(policy.boundary("unselected.name"), None);
    Ok(())
}

fn adaptation_policy() -> Result<ecspect_core::raw_document::FlatKeyPolicy, Error> {
    SchemaCompiler::new(BTreeMap::new())?
        .compile(serde_json::from_value(json!({
            "format_version":1,"fields":{
                "process.parent.pid":{},"process.parent.name":{},"process.name":{},
                "labels":{},"entity.raw.evidence":{"raw_type":"json","cardinality":"scalar"}
            }
        }))?)?
        .flat_key_policy()
}

#[test]
fn flat_mixed_nested_have_identical_exact_canonical_documents() -> Result<(), Error> {
    let policy = adaptation_policy()?;
    for (raw, source) in [
        (
            r#" {"process.parent.pid":9007199254740993} "#,
            "/process.parent.pid",
        ),
        (
            r#"{"process":{"parent.pid":9007199254740993}}"#,
            "/process/parent.pid",
        ),
        (
            r#"{"process":{"parent":{"pid":9007199254740993}}}"#,
            "/process/parent/pid",
        ),
    ] {
        let adapted = policy.adapt(raw.as_bytes())?;
        assert_eq!(adapted.original_bytes(), raw.as_bytes());
        assert_eq!(
            adapted.document().write_compact()?,
            r#"{"process":{"parent":{"pid":9007199254740993}}}"#
        );
        assert_eq!(
            adapted.source_paths("/process/parent/pid"),
            Some([source.to_string()].as_slice())
        );
        assert_eq!(
            adapted.document().to_value_exact()?["process"]["parent"]["pid"],
            json!(9007199254740993_u64)
        );
        let compact = adapted.document().write_compact()?;
        assert_eq!(
            policy
                .adapt(compact.as_bytes())?
                .document()
                .write_compact()?,
            compact
        );
    }
    Ok(())
}

#[test]
fn flat_complementary_branches_and_literal_boundaries_are_preserved() -> Result<(), Error> {
    let policy = adaptation_policy()?;
    for (raw, expected) in [
        (
            r#"{"process.parent.pid":42,"process":{"name":"curl"}}"#,
            r#"{"process":{"name":"curl","parent":{"pid":42}}}"#,
        ),
        (
            r#"{"labels.a.b":"one","labels":{"c.d":"two"}}"#,
            r#"{"labels":{"a.b":"one","c.d":"two"}}"#,
        ),
        (
            r#"{"entity.raw.evidence":{"a..b":{"c.d":null}},"labels.a..b":"literal"}"#,
            r#"{"entity":{"raw":{"evidence":{"a..b":{"c.d":null}}}},"labels":{"a..b":"literal"}}"#,
        ),
        (
            r#"{"process.parent.pid":null,"extra":{"empty":{},"n":1.2345678901234567890123456789,"x":1e9999}}"#,
            r#"{"extra":{"empty":{},"n":1.2345678901234567890123456789,"x":1e9999},"process":{"parent":{"pid":null}}}"#,
        ),
    ] {
        assert_eq!(
            policy.adapt(raw.as_bytes())?.document().write_compact()?,
            expected
        );
    }
    let adapted = policy.adapt(br#"{"labels.a~/b":"value"}"#)?;
    assert_eq!(
        adapted.source_paths("/labels/a~0~1b"),
        Some(["/labels.a~0~1b".to_string()].as_slice())
    );
    Ok(())
}

#[test]
fn flat_collisions_report_both_original_locations() -> Result<(), Error> {
    let policy = adaptation_policy()?;
    for (raw, first, second) in [
        (
            r#"{"process.parent.pid":42,"process":{"parent":{"pid":42}}}"#,
            "/process.parent.pid",
            "/process/parent/pid",
        ),
        (
            r#"{"process.parent.pid":42,"process":{"parent":{"pid":43}}}"#,
            "/process.parent.pid",
            "/process/parent/pid",
        ),
        (
            r#"{"process":null,"process.parent.pid":42}"#,
            "/process",
            "/process.parent.pid",
        ),
        (
            r#"{"process.parent":{"pid":42},"process":{"parent":{"name":"curl"}}}"#,
            "/process.parent",
            "/process/parent",
        ),
        (
            r#"{"labels.a.b":"one","labels":{"a.b":"two"}}"#,
            "/labels.a.b",
            "/labels/a.b",
        ),
    ] {
        let error = policy
            .adapt(raw.as_bytes())
            .err()
            .ok_or_else(|| Error::Invalid(format!("collision accepted: {raw}")))?;
        let Error::FlatKey {
            code, source_paths, ..
        } = error
        else {
            return Err(Error::Invalid(format!(
                "unexpected adaptation error: {error}"
            )));
        };
        assert_eq!(code, "collision");
        assert!(source_paths.iter().any(|p| p == first), "{source_paths:?}");
        assert!(source_paths.iter().any(|p| p == second), "{source_paths:?}");
    }
    Ok(())
}

#[test]
fn flat_arrays_keep_occurrences_and_refuse_unknown_or_empty_paths() -> Result<(), Error> {
    let policy = adaptation_policy()?;
    let raw = br#"{"process":[{"parent.pid":42},{"parent.pid":43}]}"#;
    let adapted = policy.adapt(raw)?;
    assert_eq!(
        adapted.document().write_compact()?,
        r#"{"process":[{"parent":{"pid":42}},{"parent":{"pid":43}}]}"#
    );
    assert_eq!(
        adapted.source_paths("/process/1/parent/pid"),
        Some(["/process/1/parent.pid".to_string()].as_slice())
    );
    for raw in [
        r#"{"unknown.key":42}"#,
        r#"{"process.unknown":42}"#,
        r#"{"process..name":"x"}"#,
        r#"{".process.name":"x"}"#,
        r#"{"process.name.":"x"}"#,
        r#"{"process.0.parent.pid":42}"#,
        r#"{"entity.raw.evidence.a":42}"#,
    ] {
        assert!(policy.adapt(raw.as_bytes()).is_err(), "{raw}");
    }
    Ok(())
}

#[test]
fn flat_expansion_counts_implicit_nodes_and_depth() -> Result<(), Error> {
    use ecspect_core::raw_document::Limits;
    let policy = adaptation_policy()?;
    let raw = br#"{"process.parent.pid":42}"#;
    let exact = Limits {
        max_bytes: 1024,
        max_depth: 3,
        max_nodes: 4,
    };
    assert!(policy.adapt_with_limits(raw, exact).is_ok());
    assert!(
        policy
            .adapt_with_limits(
                raw,
                Limits {
                    max_nodes: 3,
                    ..exact
                }
            )
            .is_err()
    );
    assert!(
        policy
            .adapt_with_limits(
                raw,
                Limits {
                    max_depth: 2,
                    ..exact
                }
            )
            .is_err()
    );
    assert!(
        policy
            .adapt_with_limits(
                raw,
                Limits {
                    max_bytes: raw.len() - 1,
                    ..exact
                }
            )
            .is_err()
    );
    Ok(())
}

#[test]
fn flat_provenance_has_a_cumulative_budget() -> Result<(), Error> {
    let policy = adaptation_policy()?;
    let raw = serde_json::to_vec(&json!({"x".repeat(1000):vec![0;10000]}))?;
    // Small input, long inherited pointers: event node/byte limits alone cannot
    // bound the retained provenance to the compatibility budget.
    assert!(raw.len() < 32 * 1024);
    assert!(policy.adapt(&raw).is_err());
    Ok(())
}

#[test]
fn flat_object_provenance_retains_explicit_and_complementary_contributors() -> Result<(), Error> {
    let policy = adaptation_policy()?;
    for raw in [
        br#"{"process":{"parent":{"name":"curl"}},"process.parent.pid":42}"#.as_slice(),
        br#"{"process":{"parent.pid":42},"process.parent":{"name":"curl"}}"#,
    ] {
        let adapted = policy.adapt(raw)?;
        let sources = adapted
            .source_paths("/process/parent")
            .ok_or_else(|| Error::Invalid("missing parent provenance".into()))?;
        assert_eq!(sources.len(), 2, "{sources:?}");
    }
    let adapted =
        policy.adapt(br#"{"process":{"parent":{"name":"curl"}},"process.parent.pid":42}"#)?;
    assert_eq!(
        adapted.source_paths("/process/parent"),
        Some(
            [
                "/process.parent.pid".to_string(),
                "/process/parent".to_string()
            ]
            .as_slice()
        )
    );
    assert_eq!(
        adapted.source_paths("/process/parent/pid"),
        Some(["/process.parent.pid".to_string()].as_slice())
    );
    Ok(())
}

#[test]
fn flat_budget_errors_distinguish_source_and_canonical_paths() -> Result<(), Error> {
    let policy = adaptation_policy()?;
    for width in 1000..1010 {
        let raw =
            serde_json::to_vec(&json!({format!("labels.{}", "x".repeat(width)):vec![0;10000]}))?;
        let Err(Error::FlatKey {
            code,
            canonical_path,
            source_paths,
        }) = policy.adapt(&raw)
        else {
            return Err(Error::Invalid(
                "expected a localized provenance refusal".into(),
            ));
        };
        assert_eq!(code, "provenance_limit");
        assert!(
            canonical_path.starts_with("/labels/"),
            "width {width}: canonical {canonical_path}"
        );
        assert!(
            source_paths.iter().all(|p| p.starts_with("/labels.")),
            "width {width}: source {source_paths:?}"
        );
    }
    Ok(())
}

#[test]
fn flat_compact_output_budget_has_an_exact_boundary() -> Result<(), Error> {
    use ecspect_core::raw_document::Limits;
    let policy = adaptation_policy()?;
    let budget = 4 * 1024 * 1024;
    let limits = Limits {
        max_bytes: 5 * 1024 * 1024,
        ..Limits::default()
    };
    let raw = serde_json::to_vec(&json!({"extra":"x".repeat(budget - r#"{"extra":""}"#.len())}))?;
    assert_eq!(raw.len(), budget);
    assert_eq!(
        policy
            .adapt_with_limits(&raw, limits)?
            .document()
            .write_compact()?
            .len(),
        budget
    );
    let raw =
        serde_json::to_vec(&json!({"extra":"x".repeat(budget - r#"{"extra":""}"#.len() + 1)}))?;
    assert!(matches!(
        policy.adapt_with_limits(&raw, limits),
        Err(Error::FlatKey {
            code: "output_limit",
            ..
        })
    ));
    Ok(())
}

#[test]
fn forbidden_only_fields_have_equivalent_active_and_inactive_branches() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiler.compile(serde_json::from_value(json!({
        "format_version":1,"fields":{"event.action":{"cardinality":"scalar"}},
        "variant":{"field":"event.action","cases":{
            "deny":{"forbidden":["process.pid","container.labels"]},"allow":{}
        }}
    }))?)?;
    let policy = plan.flat_key_policy()?;
    for action in ["deny", "allow"] {
        let nested = serde_json::to_vec(
            &json!({"event":{"action":action},"process":{"pid":1},"container":{"labels":{"a.b":"literal"}}}),
        )?;
        let flat = serde_json::to_vec(
            &json!({"event.action":action,"process.pid":1,"container.labels.a.b":"literal"}),
        )?;
        let expected = plan.validate(&RawDocument::parse(&nested)?);
        let adapted = policy.adapt(&flat)?;
        assert_eq!(
            adapted.document().write_compact()?,
            RawDocument::parse(&nested)?.write_compact()?
        );
        let observed = plan.validate(adapted.document());
        assert_eq!(
            serde_json::to_value(&observed)?,
            serde_json::to_value(&expected)?
        );
        assert_eq!(expected.len(), if action == "deny" { 2 } else { 0 });
    }
    assert_eq!(policy.boundary("process.pid"), Some(KeyBoundary::Leaf));
    assert_eq!(
        policy.boundary("container.labels"),
        Some(KeyBoundary::Dictionary)
    );
    Ok(())
}
