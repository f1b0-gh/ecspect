use ecspect_core::{Error, validation::SchemaCompiler};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn profile_requirements_validate_values_and_nonempty_alternative_groups() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiler.compile_requirements(serde_json::from_value(json!({
        "format_version":1,"domain":"identity",
        "fields":{"event.action":{"type":"keyword"}},
        "any_of":[{"source.ip":{"type":"ip"}},{"user.name":{"type":"keyword"}}]
    }))?)?;
    for (raw, accepted) in [
        (
            r#"{"event":{"action":"login"},"source":{"ip":"192.0.2.1"}}"#,
            true,
        ),
        (
            r#"{"event":{"action":["login"]},"user":{"name":"root"}}"#,
            true,
        ),
        (
            r#"{"event":{"action":"login"},"source":{"ip":"invalid"},"user":{"name":"root"}}"#,
            true,
        ),
        (r#"{"event":{"action":"login"},"user":{"name":[]}}"#, false),
        (r#"{"event":{"action":""},"user":{"name":"root"}}"#, false),
        (r#"{"event":{"action":[]},"user":{"name":"root"}}"#, false),
        (
            r#"{"event":{"action":"login"},"source":{"ip":"invalid"}}"#,
            false,
        ),
    ] {
        assert_eq!(
            plan.validate_structure_raw(raw.as_bytes())?.is_empty(),
            accepted,
            "{raw}"
        );
    }
    for source in [
        json!({"format_version":3,"domain":"identity"}),
        json!({"format_version":1,"domain":"invalid"}),
        json!({"format_version":1,"domain":"identity","any_of":[{}]}),
        json!({"format_version":1,"domain":"identity","fields":{"event.action":{"type":"long"}}}),
        json!({"format_version":1,"domain":"identity","fields":{"user.name.text":{"type":"match_only_text"}}}),
    ] {
        assert!(
            compiler
                .compile_requirements(serde_json::from_value(source)?)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn format_two_requires_every_occurrence_in_nonempty_native_object_arrays() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    for version in [1, 2] {
        let plan = compiler.compile_requirements(serde_json::from_value(json!({
            "format_version":version,"domain":"network","fields":{"dns.answers.data":{"type":"keyword"}}
        }))?)?;
        let array = br#"{"dns":{"answers":[{"data":"a"},{"data":"b"}]}}"#;
        let object = br#"{"dns":{"answers":{"data":"a"}}}"#;
        assert_eq!(plan.validate_structure_raw(array)?.is_empty(), version == 2);
        assert_eq!(
            plan.validate_structure_raw(object)?.is_empty(),
            version == 1
        );
        for raw in [
            r#"{"dns":{"answers":[]}}"#,
            r#"{"dns":{"answers":[{"data":"a"},{}]}}"#,
        ] {
            assert!(!plan.validate_structure_raw(raw.as_bytes())?.is_empty());
        }
    }
    Ok(())
}

#[test]
fn requirement_semantics_remain_explicit_without_claiming_provenance() -> Result<(), Error> {
    let compiler = SchemaCompiler::new(BTreeMap::new())?;
    let plan = compiler.compile_requirements(serde_json::from_value(json!({
        "format_version":2,"domain":"identity","fields":{"user.id":{"type":"keyword","semantics":{"role":"actor","stable":true}}}
    }))?)?;
    assert!(
        plan.validate_structure_raw(br#"{"user":{"id":"u"}}"#)?
            .is_empty()
    );
    let need = &plan.requirements().fields["user.id"];
    assert!(
        need.semantics
            .as_ref()
            .is_some_and(|s| s.stable && s.role.is_some())
    );
    Ok(())
}
