// Native query reference authority on the maintained catalogue; no conversion credit.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{NativeReferenceChain, NativeReferenceLink, Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::sync::OnceLock;
const ANCHOR: &str = "ecspect.target.query_info_observation";
const POINTER: &str = "/ecspect/target/query_info_observation";

// Evaluate the maintained definition before its outer grouping operation. This
// preserves the full leaf-contract comparison without retaining an old checkout.
fn unwrapped_definition(path: &std::path::Path) -> Result<Value, Error> {
    use std::{
        fs,
        sync::atomic::{AtomicUsize, Ordering},
    };
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let source = fs::read_to_string(path)?;
    let expression = source
        .strip_prefix("(import \"../../library/query-native-owners.ncl\") (\n")
        .and_then(|body| body.strip_suffix(")\n"))
        .ok_or_else(|| Error::Invalid("explicit query owner wrapper required".into()))?;
    let parent = path
        .parent()
        .ok_or_else(|| Error::Invalid("definition parent required".into()))?;
    let imports = regex::Regex::new(r#"import\s+"([^"]+)""#)
        .map_err(|error| Error::Invalid(error.to_string()))?;
    let mut resolved = String::new();
    let mut offset = 0;
    for capture in imports.captures_iter(expression) {
        let whole = capture
            .get(0)
            .ok_or_else(|| Error::Invalid("import match required".into()))?;
        let relative = capture
            .get(1)
            .ok_or_else(|| Error::Invalid("import path required".into()))?;
        let imported = parent.join(relative.as_str()).canonicalize()?;
        let text = imported
            .to_str()
            .ok_or_else(|| Error::Invalid("UTF-8 import required".into()))?;
        resolved.push_str(&expression[offset..whole.start()]);
        resolved.push_str("import ");
        resolved.push_str(&serde_json::to_string(text)?);
        offset = whole.end();
    }
    resolved.push_str(&expression[offset..]);
    let directory = std::env::var_os("ECSPECT_TEST_RUN")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(format!(
            "query-owner-contract-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
    fs::create_dir(&directory)?;
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let scratch = Scratch(directory);
    let input = scratch.0.join("definition.ncl");
    fs::write(&input, resolved)?;
    ecspect_core::evaluate(&input, None)
}
fn plan() -> Result<&'static ValidationPlan, Error> {
    static PLAN: OnceLock<Result<ValidationPlan, Error>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let root = super::catalogue_root();
        ValidationPlan::compile(
            &Catalogue::load(&root)?,
            &Selection::State {
                definition: "states/live_evidence".into(),
            },
        )
    })
    .as_ref()
    .map_err(|e| Error::Invalid(e.to_string()))
}
fn declaration(kind: &str, identity: &str) -> NativeReferenceLink {
    let owner = match (kind, identity) {
        ("target_query", _) => "entity.target",
        ("generating_rule", _) => "rule",
        ("query_span", "uid") => "span",
        _ => "event",
    };
    let field = if identity == "uid" {
        "id"
    } else if owner == "event" {
        "action"
    } else {
        "name"
    };
    let suffix = if owner == "event" {
        "name".to_owned()
    } else {
        format!("{identity}_ref")
    };
    NativeReferenceLink {
        binding: format!("query_info_{kind}_{suffix}"),
        reference: format!("{identity}_ref"),
        owner: owner.into(),
        field: Some(field.into()),
        scope: None,
        select_alternative: false,
    }
}
fn document(kind: &str) -> Value {
    let (native, uid, name) = match kind {
        "target_query" => (
            "/entity/target/1",
            "/entity/target/1/id",
            "/entity/target/1/name",
        ),
        "generating_rule" => ("/rule/1", "/rule/1/id", "/rule/1/name"),
        "query_span" => ("/span", "/span/id", "/event/action"),
        _ => ("/event", "", "/event/action"),
    };
    let mut owner =
        json!({"binding":kind,"native_ref":native,"name_ref":name,"statement":"select 1"});
    if kind != "query_action" {
        owner["uid_ref"] = json!(uid);
    }
    json!({"ecspect":{"target":{"query_info_observation":owner}},
        "entity":{"target":[{"type":"query_info","id":"foreign","name":"foreign"},{"type":"query_info","id":"q1","name":"query"}]},
        "rule":[{"type":"generating_rule","id":"foreign","name":"foreign"},{"type":"generating_rule","id":"q1","name":"query"}],
        "span":{"id":"q1"},"event":{"action":"query"}})
}
#[test]
fn seven_named_native_identity_routes_compile_and_resolve() -> Result<(), Error> {
    for kind in [
        "target_query",
        "generating_rule",
        "query_span",
        "query_action",
    ] {
        for identity in ["name", "uid"] {
            if kind == "query_action" && identity == "uid" {
                continue;
            }
            let chain =
                NativeReferenceChain::compile(plan()?, ANCHOR, &[declaration(kind, identity)])?;
            let bytes = serde_json::to_vec(&document(kind))?;
            let doc = RawDocument::parse(&bytes)?;
            let resolved = chain.resolve(&doc, POINTER)?;
            println!("resolved {kind}/{identity}: {}", resolved.pointer);
            assert_eq!(
                resolved.value.and_then(|v| v.string()),
                Some(if identity == "uid" { "q1" } else { "query" }),
                "{kind}/{identity}"
            );
            assert_eq!(resolved.references, [format!("{POINTER}/{identity}_ref")]);
        }
    }
    Ok(())
}
#[test]
fn native_identity_refuses_inactive_binding_and_other_owner() -> Result<(), Error> {
    for kind in [
        "target_query",
        "generating_rule",
        "query_span",
        "query_action",
    ] {
        let chain = NativeReferenceChain::compile(plan()?, ANCHOR, &[declaration(kind, "name")])?;
        for mode in 0..3 {
            let mut ctx = document(kind);
            let owner = ctx
                .pointer_mut(POINTER)
                .ok_or_else(|| Error::Invalid("fixture owner absent".into()))?;
            match mode {
                0 => owner["binding"] = json!("unrelated"),
                1 => owner["name_ref"] = json!("/event/action/"),
                _ => {
                    owner["name_ref"] = json!(if kind == "target_query" {
                        "/entity/target/0/name"
                    } else if kind == "generating_rule" {
                        "/rule/0/name"
                    } else {
                        "/rule/1/name"
                    })
                }
            }
            let bytes = serde_json::to_vec(&ctx)?;
            assert!(
                chain
                    .resolve(&RawDocument::parse(&bytes)?, POINTER)
                    .is_err(),
                "{kind}/{mode}"
            );
        }
    }
    Ok(())
}

#[test]
fn explicit_event_owner_preserves_absence_and_refuses_arrays_and_null() -> Result<(), Error> {
    let selector = plan()?.object_selector("event")?;
    assert!(
        selector
            .select(&RawDocument::parse(br#"{}"#)?)?
            .occurrences
            .is_empty()
    );
    assert_eq!(
        selector
            .select(&RawDocument::parse(br#"{"event":{"action":"query"}}"#)?)?
            .occurrences
            .len(),
        1
    );
    for raw in [
        br#"{"event":[{"action":"query"}]}"#.as_slice(),
        br#"{"event":null}"#,
        br#"{"event":"query"}"#,
    ] {
        assert!(selector.select(&RawDocument::parse(raw)?).is_err());
    }
    Ok(())
}

mod states {
    use super::*;

    const DEFINITIONS: &[&str] = &[
        "states/admin_group_inventory",
        "states/connection_state",
        "states/file_inventory",
        "states/folder_inventory",
        "states/job_inventory",
        "states/kernel_inventory",
        "states/module_inventory",
        "states/network_interface_inventory",
        "states/peripheral_inventory",
        "states/prefetch_evidence",
        "states/process_inventory",
        "states/registry_key_inventory",
        "states/registry_value_inventory",
        "states/service_inventory",
        "states/session_inventory",
        "states/startup_inventory",
        "states/startup_inventory_source",
        "states/user_query_inventory",
    ];

    #[test]
    fn remaining_query_consumers_resolve_seven_routes_and_refuse_foreign_owners()
    -> Result<(), Error> {
        let root = super::super::catalogue_root();
        let catalogue = Catalogue::load(&root)?;
        for definition in DEFINITIONS {
            println!("checking {definition}");
            let native = ValidationPlan::compile(
                &catalogue,
                &Selection::State {
                    definition: (*definition).into(),
                },
            )?;
            for kind in [
                "target_query",
                "generating_rule",
                "query_span",
                "query_action",
            ] {
                for identity in ["name", "uid"] {
                    if kind == "query_action" && identity == "uid" {
                        continue;
                    }
                    let chain = NativeReferenceChain::compile(
                        &native,
                        ANCHOR,
                        &[declaration(kind, identity)],
                    )?;
                    let bytes = serde_json::to_vec(&document(kind))?;
                    assert_eq!(
                        chain
                            .resolve(&RawDocument::parse(&bytes)?, POINTER)?
                            .value
                            .and_then(|v| v.string()),
                        Some(if identity == "uid" { "q1" } else { "query" }),
                        "{definition}/{kind}/{identity}"
                    );
                    for mode in 0..3 {
                        let mut wrong = document(kind);
                        let owner = wrong
                            .pointer_mut(POINTER)
                            .ok_or_else(|| Error::Invalid("fixture owner absent".into()))?;
                        let reference = format!("{identity}_ref");
                        match mode {
                            0 => owner["binding"] = json!("unrelated"),
                            1 => owner[&reference] = json!("/event/action/"),
                            _ => {
                                owner[&reference] = json!(if kind == "target_query" {
                                    format!(
                                        "/entity/target/0/{}",
                                        if identity == "uid" { "id" } else { "name" }
                                    )
                                } else {
                                    format!(
                                        "/rule/0/{}",
                                        if identity == "uid" { "id" } else { "name" }
                                    )
                                })
                            }
                        }
                        let bytes = serde_json::to_vec(&wrong)?;
                        assert!(
                            chain
                                .resolve(&RawDocument::parse(&bytes)?, POINTER)
                                .is_err(),
                            "{definition}/{kind}/{identity}/{mode}"
                        );
                    }
                }
            }
            for owner in ["event", "span"] {
                let selector = native.object_selector(owner)?;
                assert!(
                    selector
                        .select(&RawDocument::parse(br#"{}"#)?)?
                        .occurrences
                        .is_empty()
                );
                for invalid in [json!(null), json!([]), json!("query")] {
                    let raw = serde_json::to_vec(&json!({owner: invalid}))?;
                    assert!(
                        selector.select(&RawDocument::parse(&raw)?).is_err(),
                        "{definition}/{owner}"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn remaining_query_consumers_preserve_every_expanded_leaf_contract() -> Result<(), Error> {
        let root = super::super::catalogue_root();
        for definition in DEFINITIONS {
            let relative = format!("catalogue/{definition}/main.ncl");
            let mut original = super::unwrapped_definition(&root.join(&relative))?;
            let updated = ecspect_core::evaluate(&root.join(&relative), None)?;
            for (flat, parent, child) in [
                ("event.action", "event", "action"),
                ("span.id", "span", "id"),
            ] {
                assert!(original["schema"]["fields"].get(parent).is_none());
                let leaf = original["schema"]["fields"]
                    .as_object_mut()
                    .and_then(|fields| fields.remove(flat))
                    .ok_or_else(|| Error::Invalid("original contract required".into()))?;
                let required = leaf.get("required").cloned().unwrap_or(json!(false));
                original["schema"]["fields"][parent] =
                    json!({"cardinality":"scalar", "required":required, "fields":{child:leaf}});
            }
            original["schema"]["record_json_text"]["query_info_data"]["mode"] =
                json!("value_exact");
            assert_eq!(updated, original, "{definition}");
        }
        Ok(())
    }
}

mod records {
    use super::*;

    const DEFINITIONS: &[&str] = &[
        "records/admin_group_query_source_roots",
        "records/file_query_source_roots",
        "records/folder_query_source_roots",
        "records/job_query_source_roots",
        "records/kernel_object_query_source_roots",
        "records/module_query_source_roots",
        "records/network_connection_query_source_roots",
        "records/networks_query_source_roots",
        "records/peripheral_device_query_source_roots",
        "records/process_query_source_roots",
        "records/service_query_source_roots",
        "records/session_query_source_roots",
        "records/startup_item_query_source_roots",
        "records/user_query_source_roots",
        "records/windows_prefetch_query_source_roots",
        "records/windows_registry_key_query_source_roots",
        "records/windows_registry_value_query_source_roots",
    ];

    #[test]
    fn remaining_query_consumers_resolve_seven_routes_and_refuse_foreign_owners()
    -> Result<(), Error> {
        let root = super::super::catalogue_root();
        let catalogue = Catalogue::load(&root)?;
        for definition in DEFINITIONS {
            println!("checking {definition}");
            let native = ValidationPlan::compile(
                &catalogue,
                &Selection::Record {
                    definition: (*definition).into(),
                },
            )?;
            for kind in [
                "target_query",
                "generating_rule",
                "query_span",
                "query_action",
            ] {
                for identity in ["name", "uid"] {
                    if kind == "query_action" && identity == "uid" {
                        continue;
                    }
                    let chain = NativeReferenceChain::compile(
                        &native,
                        ANCHOR,
                        &[declaration(kind, identity)],
                    )?;
                    let bytes = serde_json::to_vec(&document(kind))?;
                    assert_eq!(
                        chain
                            .resolve(&RawDocument::parse(&bytes)?, POINTER)?
                            .value
                            .and_then(|v| v.string()),
                        Some(if identity == "uid" { "q1" } else { "query" }),
                        "{definition}/{kind}/{identity}"
                    );
                    for mode in 0..3 {
                        let mut wrong = document(kind);
                        let owner = wrong
                            .pointer_mut(POINTER)
                            .ok_or_else(|| Error::Invalid("fixture owner absent".into()))?;
                        let reference = format!("{identity}_ref");
                        match mode {
                            0 => owner["binding"] = json!("unrelated"),
                            1 => owner[&reference] = json!("/event/action/"),
                            _ => {
                                owner[&reference] = json!(if kind == "target_query" {
                                    format!(
                                        "/entity/target/0/{}",
                                        if identity == "uid" { "id" } else { "name" }
                                    )
                                } else {
                                    format!(
                                        "/rule/0/{}",
                                        if identity == "uid" { "id" } else { "name" }
                                    )
                                })
                            }
                        }
                        let bytes = serde_json::to_vec(&wrong)?;
                        assert!(
                            chain
                                .resolve(&RawDocument::parse(&bytes)?, POINTER)
                                .is_err(),
                            "{definition}/{kind}/{identity}/{mode}"
                        );
                    }
                }
            }
            for owner in ["event", "span"] {
                let selector = native.object_selector(owner)?;
                assert!(
                    selector
                        .select(&RawDocument::parse(br#"{}"#)?)?
                        .occurrences
                        .is_empty()
                );
                for invalid in [json!(null), json!([]), json!("query")] {
                    let raw = serde_json::to_vec(&json!({owner: invalid}))?;
                    assert!(
                        selector.select(&RawDocument::parse(&raw)?).is_err(),
                        "{definition}/{owner}"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn remaining_query_consumers_preserve_every_expanded_leaf_contract() -> Result<(), Error> {
        let root = super::super::catalogue_root();
        for definition in DEFINITIONS {
            let relative = format!("catalogue/{definition}/main.ncl");
            let mut original = super::unwrapped_definition(&root.join(&relative))?;
            let updated = ecspect_core::evaluate(&root.join(&relative), None)?;
            for (flat, parent, child) in [
                ("event.action", "event", "action"),
                ("span.id", "span", "id"),
            ] {
                assert!(original["schema"]["fields"].get(parent).is_none());
                let leaf = original["schema"]["fields"]
                    .as_object_mut()
                    .and_then(|fields| fields.remove(flat))
                    .ok_or_else(|| Error::Invalid("original contract required".into()))?;
                let required = leaf.get("required").cloned().unwrap_or(json!(false));
                original["schema"]["fields"][parent] =
                    json!({"cardinality":"scalar", "required":required, "fields":{child:leaf}});
            }
            original["schema"]["record_json_text"]["query_info_data"]["mode"] =
                json!("value_exact");
            assert_eq!(updated, original, "{definition}");
        }
        Ok(())
    }
}
