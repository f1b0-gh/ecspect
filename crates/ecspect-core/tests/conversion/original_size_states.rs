//! Independent contexts and exact output checks for explicitly selected State scopes.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{env, fs};

// Source identities/actions checked against the pinned OCSF 1.9.0 inventory.
// The final boolean distinguishes Log/Collect from Query; it is not inferred
// from the conversion declaration being tested.
const CASES: &[(&str, u64, &str, bool)] = &[
    ("admin_group_query", 5009, "admin_group_inventory", false),
    (
        "cloud_resources_inventory_info",
        5023,
        "cloud_resource_inventory",
        true,
    ),
    ("config_state", 5002, "configuration_assessment", true),
    ("config_state", 5002, "configuration_inventory", true),
    ("network_connection_query", 5012, "connection_state", false),
    (
        "device_config_state_change",
        5019,
        "device_security_state_change",
        true,
    ),
    ("file_query", 5007, "file_inventory", false),
    ("folder_query", 5008, "folder_inventory", false),
    ("job_query", 5010, "job_inventory", false),
    ("kernel_object_query", 5006, "kernel_inventory", false),
    ("evidence_info", 5040, "live_evidence", false),
    ("evidence_info", 5040, "live_evidence_source", false),
    ("module_query", 5011, "module_inventory", false),
    ("networks_query", 5013, "network_interface_inventory", false),
    ("osint_inventory_info", 5021, "osint_inventory", true),
    ("patch_state", 5004, "patch_installation_event", true),
    ("patch_state", 5004, "patch_installation_state", true),
    (
        "peripheral_device_query",
        5014,
        "peripheral_inventory",
        false,
    ),
    ("win/prefetch_query", 205019, "prefetch_evidence", false),
    ("process_query", 5015, "process_inventory", false),
    (
        "win/registry_key_query",
        205004,
        "registry_key_inventory",
        false,
    ),
    (
        "win/registry_value_query",
        205005,
        "registry_value_inventory",
        false,
    ),
    ("service_query", 5016, "service_inventory", false),
    ("session_query", 5017, "session_inventory", false),
    ("software_info", 5020, "software_inventory", true),
    ("software_info", 5020, "software_sbom_inventory", true),
    ("startup_item_query", 5022, "startup_inventory", false),
    (
        "startup_item_query",
        5022,
        "startup_inventory_source",
        false,
    ),
    ("user_inventory", 5003, "user_inventory", true),
    ("user_query", 5018, "user_query_inventory", false),
];

fn incompatible_scope(scope: &str) -> Option<&str> {
    match scope {
        "configuration_assessment" => Some("configuration_inventory"),
        "configuration_inventory" => Some("configuration_assessment"),
        "patch_installation_event" => Some("patch_installation_state"),
        "patch_installation_state" => Some("patch_installation_event"),
        "software_inventory" => Some("software_sbom_inventory"),
        "software_sbom_inventory" => Some("software_inventory"),
        "startup_inventory_source" => Some("startup_inventory"),
        "live_evidence_source" => Some("live_evidence"),
        _ => None,
    }
}

fn subject_paths(scope: &str) -> &[&str] {
    match scope {
        "admin_group_inventory" => &["/group"],
        "cloud_resource_inventory" => &["/cloud"],
        "configuration_assessment" => &["/entity/target"],
        "configuration_inventory"
        | "device_security_state_change"
        | "patch_installation_event"
        | "patch_installation_state"
        | "software_inventory" => &["/host"],
        "connection_state" | "process_inventory" => &["/process"],
        "file_inventory" | "folder_inventory" | "prefetch_evidence" => &["/file"],
        "job_inventory" => &["/entity", "/ecspect/target/job"],
        "kernel_inventory" | "peripheral_inventory" | "startup_inventory" => &["/entity/name"],
        "live_evidence" => &["/ecspect/target/query/evidence_type"],
        "live_evidence_source" => &["/ecspect/target/query/source_evidence"],
        "module_inventory" => &["/ecspect/target/module"],
        "network_interface_inventory" => {
            &["/entity/target/0/ecspect/network_interface/source/name_ref"]
        }
        "osint_inventory" => &["/threat/indicator"],
        "registry_key_inventory" | "registry_value_inventory" => &["/registry"],
        "service_inventory" => &["/service"],
        "session_inventory" => &["/entity/id"],
        "software_sbom_inventory" => &["/package/0/ecspect/component/role"],
        "startup_inventory_source" => &["/ecspect/target/startup/source_child/process_ref"],
        "user_inventory" | "user_query_inventory" => &["/user"],
        _ => &[],
    }
}

fn context(
    root: &std::path::Path,
    scope: &str,
    activity: u64,
    action: &str,
) -> Result<Value, Error> {
    if matches!(activity, 0 | 99) {
        return Ok(json!({"@timestamp":"2026-11-20T12:00:00Z",
            "event":{"kind":"event","dataset":"qualification.original_size"},
            "ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id",
                "reason":if activity==0 {"unknown_value"} else {"unsupported"}}]}}}));
    }
    let dir = root.join("fixtures/original-size-states");
    let mut value: Value = serde_json::from_slice(&fs::read(dir.join(format!("{scope}.json")))?)?;
    value["event"]["action"] = json!(action);
    Ok(value)
}

fn refused(
    plan: &ConversionPlan,
    source: &[u8],
    context: &Value,
    reason: &str,
) -> Result<(), Error> {
    let bytes = serde_json::to_vec(context)?;
    let result = plan.project(source, &bytes)?;
    assert!(result.candidate.is_none());
    assert_eq!(serde_json::to_value(result.report.refusal)?, reason);
    Ok(())
}

#[test]
#[ignore = "explicit maintained State scope campaign; independent contexts and compact witnesses"]
fn original_size_states_preserve_explicit_scopes_and_context() -> Result<(), Error> {
    let root = super::maintained_size_root()?;
    let catalogue = Catalogue::load(&root)?;
    let filter = env::var("ECSPECT_STATE_SIZE_SCOPE").ok();
    assert!(
        filter
            .as_ref()
            .is_none_or(|f| CASES.iter().any(|(_, _, s, _)| s == f))
    );
    let output = env::var_os("ECSPECT_STATE_SIZE_WITNESS")
        .ok_or_else(|| Error::Invalid("state witness path required".into()))?;
    let mut accepted = 0;
    let mut refused_values = 0;
    let mut refused_contexts = 0;
    let mut refused_actions = 0;
    let mut refused_subjects = 0;
    let mut refused_scopes = 0;
    let mut expected_scope_refusals = 0;
    let mut refused_conflicts = 0;
    let mut refused_headers = 0;
    let mut routes = 0;
    let mut scopes = Vec::new();
    for &(source_class, uid, scope, collect) in CASES {
        if filter.as_ref().is_some_and(|f| f != scope) {
            continue;
        }
        let id = format!(
            "ocsf.{}.original_size.{scope}",
            source_class.replace('/', "_")
        );
        let plan = ConversionPlan::load(&catalogue, &id)?;
        assert_eq!(plan.identity().id, id);
        let known: &[(u64, &str)] = if collect {
            &[(1, "log"), (2, "collect")]
        } else {
            &[(1, "query")]
        };
        let expected_codes: std::collections::BTreeSet<_> =
            known.iter().map(|(v, _)| *v).chain([0, 99]).collect();
        assert_eq!(
            plan.routes()
                .iter()
                .flat_map(|r| r.source_activities.iter().copied())
                .collect::<std::collections::BTreeSet<_>>(),
            expected_codes
        );
        if incompatible_scope(scope).is_some() {
            expected_scope_refusals += known.len();
        }
        let mut witnesses = Vec::new();
        for &(activity, action) in known.iter().chain([(0, ""), (99, "")].iter()) {
            routes += 1;
            let route = plan
                .routes()
                .iter()
                .find(|r| r.source_activities.contains(&activity))
                .ok_or_else(|| Error::Invalid("missing tested route".into()))?;
            let expected_target = if matches!(activity, 0 | 99) {
                json!({"kind":"record", "definition":"records/unclassified"})
            } else {
                json!({"kind":"state", "definition":format!("states/{scope}")})
            };
            assert_eq!(serde_json::to_value(&route.target)?, expected_target);
            let base = context(&root, scope, activity, action)?;
            let bytes = serde_json::to_vec(&base)?;
            for size in [None, Some(0_i64), Some(9007199254740993), Some(i64::MAX)] {
                let mut source = json!({"class_uid":uid,"activity_id":activity,"raw_data":"é"});
                let mut expected = base.clone();
                if let Some(value) = size {
                    source["raw_data_size"] = json!(value);
                    expected["event"]["ecspect"]["original"]["size"] = json!(value);
                }
                let raw = serde_json::to_vec(&source)?;
                let result = plan.project(&raw, &bytes)?;
                let actual = result.candidate.as_deref().ok_or_else(|| {
                    Error::Invalid(format!("{scope}/{activity}: {:?}", result.report.refusal))
                })?;
                assert_eq!(serde_json::from_str::<Value>(actual)?, expected);
                assert!(!result.report.complete_source_conversion);
                assert_eq!(result.report.unconverted_source_attributes, ["raw_data"]);
                if size.is_none() || size == Some(i64::MAX) {
                    witnesses.push(json!({"source":source,"context":base,"expected":expected,"candidate":actual,"candidate_sha256":result.report.candidate_sha256,"effects":result.report.rules}));
                }
                accepted += 1;
            }
            for value in [
                json!(null),
                json!(-1),
                json!("7"),
                json!(9223372036854775808_u64),
            ] {
                let source = serde_json::to_vec(
                    &json!({"class_uid":uid,"activity_id":activity,"raw_data_size":value}),
                )?;
                refused(&plan, &source, &base, "source_value")?;
                refused_values += 1;
            }
            let source = serde_json::to_vec(
                &json!({"class_uid":uid,"activity_id":activity,"raw_data_size":0}),
            )?;
            let mut same = base.clone();
            same["event"]["ecspect"]["original"]["size"] = json!(0);
            let same_bytes = serde_json::to_vec(&same)?;
            let result = plan.project(&source, &same_bytes)?;
            let candidate = result
                .candidate
                .as_deref()
                .ok_or_else(|| Error::Invalid("same value refused".into()))?;
            assert_eq!(serde_json::from_str::<Value>(candidate)?, same);
            assert_eq!(
                serde_json::to_value(result.report.rules[0].effect)?,
                "already_present"
            );
            accepted += 1;
            same["event"]["ecspect"]["original"]["size"] = json!(1);
            refused(&plan, &source, &same, "target_conflict")?;
            refused_conflicts += 1;
            let mut wrong = base.clone();
            // Unclassified records have no selected State kind. Their refusal
            // tests the ECS vocabulary, whereas known routes test State identity.
            wrong["event"]["kind"] = json!(if matches!(activity, 0 | 99) {
                "__invalid_ecs_kind"
            } else if base["event"]["kind"] == "event" {
                "asset"
            } else {
                "event"
            });
            refused(&plan, &source, &wrong, "target_invalid")?;
            refused_contexts += 1;
            if !matches!(activity, 0 | 99) {
                if let Some(other) = incompatible_scope(scope) {
                    let wrong_scope = context(&root, other, activity, action)?;
                    refused(&plan, &source, &wrong_scope, "target_invalid")?;
                    refused_scopes += 1;
                }
                let paths = subject_paths(scope);
                assert!(!paths.is_empty());
                let mut missing = base.clone();
                for path in paths {
                    let (parent, key) = path
                        .rsplit_once('/')
                        .ok_or_else(|| Error::Invalid("fixture path".into()))?;
                    let object = missing
                        .pointer_mut(parent)
                        .and_then(Value::as_object_mut)
                        .ok_or_else(|| {
                            Error::Invalid(format!("missing fixture parent {parent}"))
                        })?;
                    assert!(object.remove(key).is_some(), "{scope}: {path}");
                }
                refused(&plan, &source, &missing, "target_invalid")?;
                refused_subjects += 1;
                for wrong_action in [
                    None,
                    Some(json!(null)),
                    Some(json!("unknown")),
                    Some(json!([action])),
                    Some(json!(if action == "log" { "collect" } else { "log" })),
                ] {
                    let mut wrong = base.clone();
                    if let Some(v) = wrong_action {
                        wrong["event"]["action"] = v;
                    } else {
                        wrong["event"]
                            .as_object_mut()
                            .ok_or_else(|| Error::Invalid("fixture event object".into()))?
                            .remove("action");
                    }
                    refused(&plan, &source, &wrong, "context_action")?;
                    refused_actions += 1;
                }
            }
        }
        let invalid =
            serde_json::to_vec(&json!({"class_uid":uid,"activity_id":123456,"raw_data_size":0}))?;
        refused(&plan, &invalid, &json!({}), "source_header")?;
        refused_headers += 1;
        scopes.push(json!({"scope":scope,"source_class":source_class,"identity":plan.identity(),"witnesses":witnesses}));
        fs::write(
            &output,
            serde_json::to_vec_pretty(&json!({"complete_campaign":false,"scopes":scopes}))?,
        )?;
    }
    assert_eq!(accepted, routes * 5);
    assert_eq!(refused_values, routes * 4);
    assert_eq!(refused_conflicts, routes);
    assert_eq!(refused_contexts, routes);
    assert_eq!(refused_headers, scopes.len());
    assert_eq!(refused_subjects, routes - scopes.len() * 2);
    assert_eq!(refused_scopes, expected_scope_refusals);
    assert_eq!(refused_actions, (routes - scopes.len() * 2) * 5);
    fs::write(
        output,
        serde_json::to_vec_pretty(
            &json!({"complete_campaign":true,"complete_source_conversion":false,"catalogue_root":root,"scopes":scopes,
      "counts":{"routes":routes,"accepted":accepted,"values_refused":refused_values,"contexts_refused":refused_contexts,"actions_refused":refused_actions,"subjects_refused":refused_subjects,"scopes_refused":refused_scopes,"conflicts_refused":refused_conflicts,"headers_refused":refused_headers}}),
        )?,
    )?;
    Ok(())
}

#[test]
#[ignore = "maintained unmapped State campaign with explicit scope and independent subjects"]
fn maintained_state_unmapped_scopes_and_contexts() -> Result<(), Error> {
    let root = super::unmapped_family::root()?;
    let catalogue = Catalogue::load(&root)?;
    let filter = env::var("ECSPECT_UNMAPPED_SCOPE").ok();
    assert!(
        filter
            .as_ref()
            .is_none_or(|f| CASES.iter().any(|(_, _, s, _)| s == f))
    );
    let mut families = Vec::new();
    for &(source, uid, scope, collect) in CASES {
        if filter.as_ref().is_some_and(|f| f != scope) {
            continue;
        }
        let plan = ConversionPlan::load(
            &catalogue,
            &format!("ocsf.{}.unmapped.{scope}", source.replace('/', "_")),
        )?;
        assert_eq!(plan.identity().source.class, source);
        assert_eq!(plan.identity().source.class_uid, uid);
        let known: &[(u64, &str)] = if collect {
            &[(1, "log"), (2, "collect")]
        } else {
            &[(1, "query")]
        };
        assert_eq!(
            plan.routes()
                .iter()
                .flat_map(|r| r.source_activities.iter().copied())
                .collect::<std::collections::BTreeSet<_>>(),
            known.iter().map(|(id, _)| *id).chain([0, 99]).collect()
        );
        let mut reports = Vec::new();
        for &(activity, action) in known.iter().chain([(0, ""), (99, "")].iter()) {
            let route = plan
                .routes()
                .iter()
                .find(|r| r.source_activities.contains(&activity))
                .ok_or_else(|| Error::Invalid("missing State route".into()))?;
            assert_eq!(
                serde_json::to_value(&route.target)?,
                if matches!(activity, 0 | 99) {
                    json!({"kind":"record","definition":"records/unclassified"})
                } else {
                    json!({"kind":"state","definition":format!("states/{scope}")})
                }
            );
            let base = context(&root, scope, activity, action)?;
            let mut report = super::unmapped_family::exercise(&plan, uid, activity, &base)?;
            let mut refused = 0;
            let mut wrong = base.clone();
            wrong["event"]["kind"] = json!(if matches!(activity, 0 | 99) {
                "__invalid_ecs_kind"
            } else if base["event"]["kind"] == "event" {
                "asset"
            } else {
                "event"
            });
            super::unmapped_family::refuse_context(&plan, uid, activity, &wrong, "target_invalid")?;
            refused += 1;
            if !matches!(activity, 0 | 99) {
                if let Some(other) = incompatible_scope(scope) {
                    let ctx = context(&root, other, activity, action)?;
                    super::unmapped_family::refuse_context(
                        &plan,
                        uid,
                        activity,
                        &ctx,
                        "target_invalid",
                    )?;
                    refused += 1;
                }
                let mut missing = base.clone();
                assert!(!subject_paths(scope).is_empty());
                for path in subject_paths(scope) {
                    let (parent, key) = path
                        .rsplit_once('/')
                        .ok_or_else(|| Error::Invalid("fixture subject path".into()))?;
                    assert!(
                        missing
                            .pointer_mut(parent)
                            .and_then(Value::as_object_mut)
                            .ok_or_else(|| Error::Invalid("fixture subject parent".into()))?
                            .remove(key)
                            .is_some()
                    );
                }
                super::unmapped_family::refuse_context(
                    &plan,
                    uid,
                    activity,
                    &missing,
                    "target_invalid",
                )?;
                refused += 1;
                for value in [
                    None,
                    Some(json!(null)),
                    Some(json!("unknown")),
                    Some(json!([action])),
                    Some(json!(if action == "log" { "collect" } else { "log" })),
                ] {
                    let mut wrong = base.clone();
                    if let Some(v) = value {
                        wrong["event"]["action"] = v;
                    } else {
                        wrong["event"]
                            .as_object_mut()
                            .ok_or_else(|| Error::Invalid("fixture event".into()))?
                            .remove("action");
                    }
                    super::unmapped_family::refuse_context(
                        &plan,
                        uid,
                        activity,
                        &wrong,
                        "context_action",
                    )?;
                    refused += 1;
                }
            }
            report["context_refused"] = json!(refused);
            reports.push(report);
        }
        families.push(json!({"scope":scope,"identity":plan.identity(),"routes":reports}));
    }
    assert!(!families.is_empty());
    super::unmapped_family::write_campaign(&root, "state", families)
}

#[test]
#[ignore = "maintained count State campaign with explicit scope and independent subjects"]
fn maintained_state_count_scopes_and_contexts() -> Result<(), Error> {
    let root = super::count_family::root()?;
    let catalogue = Catalogue::load(&root)?;
    let filter = env::var("ECSPECT_COUNT_SCOPE").ok();
    assert!(
        filter
            .as_ref()
            .is_none_or(|f| CASES.iter().any(|(_, _, s, _)| s == f))
    );
    let mut families = Vec::new();
    for &(source, uid, scope, collect) in CASES {
        if filter.as_ref().is_some_and(|f| f != scope) {
            continue;
        }
        let plan = ConversionPlan::load(
            &catalogue,
            &format!("ocsf.{}.count.{scope}", source.replace('/', "_")),
        )?;
        assert_eq!(plan.identity().source.class, source);
        assert_eq!(plan.identity().source.class_uid, uid);
        let known: &[(u64, &str)] = if collect {
            &[(1, "log"), (2, "collect")]
        } else {
            &[(1, "query")]
        };
        assert_eq!(
            plan.routes()
                .iter()
                .flat_map(|r| r.source_activities.iter().copied())
                .collect::<std::collections::BTreeSet<_>>(),
            known.iter().map(|(id, _)| *id).chain([0, 99]).collect()
        );
        let mut reports = Vec::new();
        for &(activity, action) in known.iter().chain([(0, ""), (99, "")].iter()) {
            let route = plan
                .routes()
                .iter()
                .find(|r| r.source_activities.contains(&activity))
                .ok_or_else(|| Error::Invalid("missing State route".into()))?;
            assert_eq!(
                serde_json::to_value(&route.target)?,
                if matches!(activity, 0 | 99) {
                    json!({"kind":"record","definition":"records/unclassified"})
                } else {
                    json!({"kind":"state","definition":format!("states/{scope}")})
                }
            );
            let base = context(&root, scope, activity, action)?;
            let mut report = super::count_family::exercise(&plan, uid, activity, &base)?;
            let mut refused = 0;
            let mut wrong = base.clone();
            wrong["event"]["kind"] = json!(if matches!(activity, 0 | 99) {
                "__invalid_ecs_kind"
            } else if base["event"]["kind"] == "event" {
                "asset"
            } else {
                "event"
            });
            super::count_family::refuse_context(&plan, uid, activity, &wrong, "target_invalid")?;
            refused += 1;
            if !matches!(activity, 0 | 99) {
                if let Some(other) = incompatible_scope(scope) {
                    let ctx = context(&root, other, activity, action)?;
                    super::count_family::refuse_context(
                        &plan,
                        uid,
                        activity,
                        &ctx,
                        "target_invalid",
                    )?;
                    refused += 1;
                }
                let mut missing = base.clone();
                assert!(!subject_paths(scope).is_empty());
                for path in subject_paths(scope) {
                    let (parent, key) = path
                        .rsplit_once('/')
                        .ok_or_else(|| Error::Invalid("fixture subject path".into()))?;
                    assert!(
                        missing
                            .pointer_mut(parent)
                            .and_then(Value::as_object_mut)
                            .ok_or_else(|| Error::Invalid("fixture subject parent".into()))?
                            .remove(key)
                            .is_some()
                    );
                }
                super::count_family::refuse_context(
                    &plan,
                    uid,
                    activity,
                    &missing,
                    "target_invalid",
                )?;
                refused += 1;
                for value in [
                    None,
                    Some(json!(null)),
                    Some(json!("unknown")),
                    Some(json!([action])),
                    Some(json!(if action == "log" { "collect" } else { "log" })),
                ] {
                    let mut wrong = base.clone();
                    if let Some(v) = value {
                        wrong["event"]["action"] = v;
                    } else {
                        wrong["event"]
                            .as_object_mut()
                            .ok_or_else(|| Error::Invalid("fixture event".into()))?
                            .remove("action");
                    }
                    super::count_family::refuse_context(
                        &plan,
                        uid,
                        activity,
                        &wrong,
                        "context_action",
                    )?;
                    refused += 1;
                }
            }
            report["context_refused"] = json!(refused);
            reports.push(report);
        }
        families.push(json!({"scope":scope,"identity":plan.identity(),"routes":reports}));
    }
    assert!(!families.is_empty());
    super::count_family::write_campaign(&root, "state", families)
}
