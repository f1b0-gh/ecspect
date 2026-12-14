use ecspect_core::{Error, elastic::Plan, evaluate};
use serde_json::{Value, json};
use std::path::Path;
fn definition() -> Result<Value, Error> {
    evaluate(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("models/elastic/esxi.ncl"),
        None,
    )
}
fn event() -> Result<Value, Error> {
    Ok(serde_json::from_str(include_str!(
        "../models/elastic/event.json"
    ))?)
}

#[test]
fn prepares_strict_mapping_and_preserves_document_and_correspondences() -> Result<(), Error> {
    let definition = definition()?;
    let plan = Plan::from_definition(definition.clone())?;
    let mapping = plan.mapping();
    assert_eq!(plan.compatibility()["ecs_validation"]["mandatory"], true);
    assert_eq!(
        plan.compatibility()["ecs_validation"]["native_fields_checked"],
        11
    );
    assert_eq!(
        plan.compatibility()["ecs_validation"]["custom_fields_checked"],
        2
    );
    assert_eq!(mapping["mappings"]["dynamic"], "strict");
    assert_eq!(
        mapping["mappings"]["properties"]["source"]["properties"]["ip"],
        json!({"type":"ip"})
    );
    assert_eq!(
        mapping["mappings"]["properties"]["source"]["properties"]["port"],
        json!({"type":"long","coerce":false})
    );
    assert_eq!(
        mapping["mappings"]["properties"]["message"],
        json!({"type":"match_only_text"})
    );
    assert_eq!(
        mapping["mappings"]["properties"]["@timestamp"],
        json!({"type":"date","format":"strict_date_time"})
    );
    assert_eq!(
        mapping["mappings"]["_meta"]["correspondences"],
        definition["correspondences"]
    );
    assert_eq!(
        mapping["mappings"]["_meta"]["ecs_source_sha256"],
        "bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4"
    );
    let event = event()?;
    let bulk = plan.bulk_create("logs-esxi-experiment", "sample-1", &event)?;
    assert!(bulk.ends_with('\n'));
    let lines: Vec<&str> = bulk.lines().collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        serde_json::from_str::<Value>(lines[0])?,
        json!({"create":{"_index":"logs-esxi-experiment","_id":"sample-1"}})
    );
    assert_eq!(serde_json::from_str::<Value>(lines[1])?, event);
    Ok(())
}

#[test]
fn invalid_events_are_refused_before_bulk_preparation() -> Result<(), Error> {
    let plan = Plan::from_definition(definition()?)?;
    let valid = event()?;
    let cases = [
        ("/source/ip", json!("999.1.1.1")),
        ("/source/ip", json!(null)),
        ("/source/ip", json!(["10.0.31.5"])),
        ("/source/ip", json!(17)),
        ("/event/category", json!("authentication")),
        ("/event/category", json!([])),
        ("/event/category", json!(["invented"])),
        ("/event/outcome", json!("maybe")),
        ("/@timestamp", json!("2026-02-30T13:47:17.493Z")),
        ("/@timestamp", json!("2026-09-23T13:47:17Z")),
        ("/@timestamp", json!("2026-09-23T13:47:17.493")),
        ("/@timestamp", json!("2026-09-23T13:47:60.493Z")),
        ("/ecs/version", json!("8.0.0")),
        ("/esxi/session_id", json!(null)),
    ];
    for (path, value) in cases {
        let mut bad = valid.clone();
        let slot = bad
            .pointer_mut(path)
            .ok_or_else(|| Error::Invalid(path.into()))?;
        *slot = value;
        assert!(
            plan.bulk_create("logs-esxi-experiment", "bad", &bad)
                .is_err(),
            "accepted {path}"
        );
    }
    for value in [
        json!(-1),
        json!(65536),
        json!("443"),
        json!(443.5),
        json!(u64::MAX),
    ] {
        let mut bad = valid.clone();
        bad["source"]["port"] = value;
        assert!(plan.validate(&bad).is_err());
    }
    for port in [0, 443, 65535] {
        let mut good = valid.clone();
        good["source"]["port"] = json!(port);
        good["source"]["ip"] = json!("2001:db8::1");
        plan.validate(&good)?;
    }
    let mut bad = valid.clone();
    bad["user"]["unexpected"] = json!("x");
    assert!(plan.validate(&bad).is_err());
    let mut bad = valid.clone();
    bad["esxi"]["undeclared"] = json!("x");
    assert!(plan.validate(&bad).is_err());
    let mut bad = valid.clone();
    bad["host"] = json!({});
    assert!(plan.validate(&bad).is_err());
    let mut bad = valid.clone();
    bad["source.ip"] = json!("10.0.31.5");
    assert!(plan.validate(&bad).is_err());
    assert!(plan.validate(&json!({})).is_err());
    assert!(plan.bulk_create("Bad Index", "id", &valid).is_err());
    assert!(plan.bulk_create("valid", "", &valid).is_err());
    Ok(())
}

#[test]
fn invalid_catalogues_fail_closed() -> Result<(), Error> {
    let good = definition()?;
    // Independently specified errors, not generated from implementation decisions.
    for (path, value) in [
        ("/fields/9/kind", json!("keyword")),
        ("/fields/9/path", json!("source.invented")),
        ("/fields/9/scope", json!("custom")),
        ("/fields/4/many", json!(false)),
        ("/fields/3/values", json!(["invented"])),
        ("/fields/0/required", json!(false)),
        ("/fields/1/values", json!(["8.0.0"])),
        ("/fields/11/path", json!("user.custom")),
        ("/fields/9/path", json!("user")),
        ("/fields/11/kind", json!("geo_point")),
        ("/ecs_version", json!("8.0.0")),
    ] {
        let mut bad = good.clone();
        *bad.pointer_mut(path)
            .ok_or_else(|| Error::Invalid(path.into()))? = value;
        assert!(Plan::from_definition(bad).is_err(), "accepted {path}");
    }
    let mut bad = good.clone();
    bad["fields"][9]["typo"] = json!(true);
    assert!(Plan::from_definition(bad).is_err());
    let mut bad = good.clone();
    bad["fields"][9]["path"] = json!("user.name");
    assert!(Plan::from_definition(bad).is_err());
    let mut bad = good;
    bad["fields"][10]["minimum"] = json!(70000);
    assert!(Plan::from_definition(bad).is_err());
    Ok(())
}

#[test]
fn raw_admission_rejects_duplicates_before_map_construction() -> Result<(), Error> {
    let plan = Plan::from_definition(definition()?)?;
    let raw = include_str!("../models/elastic/event.json");
    let duplicate = raw.replace(
        "\"outcome\":\"success\"",
        "\"outcome\":\"success\",\"outcome\":\"success\"",
    );
    assert_ne!(raw, duplicate);
    assert!(
        plan.bulk_create_raw("logs-esxi-experiment", "1", duplicate.as_bytes())
            .is_err()
    );
    let bulk = plan.bulk_create_raw("logs-esxi-experiment", "1", raw.as_bytes())?;
    let document = bulk
        .lines()
        .nth(1)
        .ok_or_else(|| Error::Invalid("missing document".into()))?;
    assert_eq!(serde_json::from_str::<Value>(document)?, event()?);
    Ok(())
}

#[test]
fn native_reference_checks_implicit_containers_and_multifields() -> Result<(), Error> {
    use std::collections::BTreeMap;
    let reference = ecspect_core::ecs::EcsReference::load()?;
    let mut types = BTreeMap::from([
        ("source".into(), "object".into()),
        ("source.ip".into(), "ip".into()),
        ("process.command_line".into(), "wildcard".into()),
        ("process.command_line.text".into(), "match_only_text".into()),
    ]);
    reference.check_types(&types)?;
    types.insert("source".into(), "keyword".into());
    assert!(reference.check_types(&types).is_err());
    types.insert("source".into(), "object".into());
    types.insert("process.command_line.invented".into(), "keyword".into());
    assert!(reference.check_types(&types).is_err());
    Ok(())
}

#[test]
fn custom_namespaces_are_declared_in_nickel_and_cannot_impersonate_ecs() -> Result<(), Error> {
    let good = definition()?;
    for namespaces in [
        json!([]),
        json!(["esxi", "source"]),
        json!(["esxi", "user"]),
        json!(["esxi", "esxi"]),
        json!(["esxi", "bad.path"]),
    ] {
        let mut bad = good.clone();
        bad["custom_namespaces"] = namespaces;
        assert!(Plan::from_definition(bad).is_err());
    }
    let mut renamed = good;
    renamed["custom_namespaces"] = json!(["vendor"]);
    for field in renamed["fields"]
        .as_array_mut()
        .ok_or_else(|| Error::Invalid("missing fields".into()))?
    {
        if let Some(path) = field["path"].as_str().and_then(|p| p.strip_prefix("esxi.")) {
            field["path"] = json!(format!("vendor.{path}"));
        }
    }
    let plan = Plan::from_definition(renamed)?;
    let mut document = event()?;
    let extension = document
        .as_object_mut()
        .and_then(|o| o.remove("esxi"))
        .ok_or_else(|| Error::Invalid("missing extension".into()))?;
    document["vendor"] = extension;
    plan.validate(&document)?;
    Ok(())
}

#[test]
fn publication_type_and_scope_require_strings() -> Result<(), Error> {
    for key in ["kind", "scope"] {
        let mut source = definition()?;
        let value = source["fields"][0][key]
            .as_str()
            .ok_or_else(|| Error::Invalid("test field missing string".into()))?
            .to_owned();
        source["fields"][0][key] = json!({value:null});
        assert!(
            Plan::from_definition(source).is_err(),
            "accepted object representation for {key}"
        );
    }
    Ok(())
}
