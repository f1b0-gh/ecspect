//! A group's reported privileges do not imply a user or service permission owner.
#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    raw_document::RawDocument,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Instant};

fn check(plan: &ValidationPlan, event: &Value, accepted: bool) -> Result<(), Error> {
    let bytes = serde_json::to_vec(event)?;
    let doc = RawDocument::parse(&bytes)?;
    let report = plan.validate(&doc);
    assert_eq!(report.structure_valid(), accepted, "{event}: {report:?}");
    Ok(())
}

fn event(activity: Option<&str>) -> Result<Value, Error> {
    let mut value: Value = serde_json::from_str(include_str!(
        "../../../fixtures/conversion/email-classification/expected.json"
    ))?;
    if let Some(activity) = activity {
        value["ecspect"]["activity"] = json!(activity);
    } else {
        let ecspect = value["ecspect"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture ecspect".into()))?;
        ecspect.remove("class");
        ecspect.remove("activity");
        ecspect.insert(
            "normalization".into(),
            json!({"unmapped":[{
                "source_field":"activity_id","reason":"unknown_value","source_value":"99"
            }]}),
        );
    }
    value["entity"] = json!({"target":[
        {"id":"policy-A","ecspect":{"context":{"role":"classification_policy"}}},
        {"id":"policy-B","ecspect":{"context":{"role":"classification_policy"}}}
    ]});
    value["group"] = json!([
        {"id":"group-A","name":"same","ecspect":{"context":{"role":"policy_group"},
            "group":{"privilege_layout":"reported","privileges":["read","read","écriture"]}}},
        {"id":"group-B","name":"same","ecspect":{"context":{"role":"policy_group"},
            "group":{"privilege_layout":"reported","privileges":[]}}}
    ]);
    value["ecspect"]["target"]["email_classification_policy_link"] = json!([
        {"classification_ref":"/email/ecspect/classification/0","policy_ref":"/entity/target/0"},
        {"classification_ref":"/email/ecspect/classification/1","policy_ref":"/entity/target/1"}
    ]);
    value["ecspect"]["target"]["classification_policy_group_link"] = json!([
        {"policy_ref":"/entity/target/0","group_ref":"/group/0"},
        {"policy_ref":"/entity/target/1","group_ref":"/group/1"}
    ]);
    Ok(value)
}

#[test]
fn reported_group_privileges_keep_their_owner_and_exclude_cross_owner_references()
-> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let activities = ["send", "receive", "scan", "trace", "relay"];
    let mut selections: Vec<_> = activities
        .iter()
        .map(|activity| Selection::Event {
            definition: "events/messaging/email".into(),
            activity: (*activity).into(),
            profiles: vec!["profiles/messaging/email_source_context".into()],
        })
        .collect();
    selections.push(Selection::Record {
        definition: "records/email_activity_source_roots".into(),
    });
    let start = Instant::now();
    let plans = ValidationPlan::compile_many(&Catalogue::load(&root)?, &selections)?;
    eprintln!("preparation_seconds={:.3}", start.elapsed().as_secs_f64());
    let start = Instant::now();
    for (i, plan) in plans.iter().enumerate() {
        let value = event(activities.get(i).copied())?;
        assert!(value.get("user").is_none() && value.get("service").is_none());
        check(plan, &value, true)?;
        for privileges in [
            Value::Null,
            json!("read"),
            json!(["read", 7]),
            json!([null]),
            json!([["read"]]),
        ] {
            let mut bad = value.clone();
            bad["group"][0]["ecspect"]["group"]["privileges"] = privileges;
            check(plan, &bad, false)?;
        }
        for key in ["privileges", "privilege_layout"] {
            let mut bad = value.clone();
            bad["group"][0]["ecspect"]["group"]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("group fixture".into()))?
                .remove(key);
            check(plan, &bad, false)?;
        }
        for key in [
            "privilege_refs",
            "permission_owner_ref",
            "primary_subject_ref",
            "type_ref",
        ] {
            let mut bad = value.clone();
            bad["group"][0]["ecspect"]["group"][key] = if key == "privilege_refs" {
                json!([])
            } else {
                json!("/user")
            };
            check(plan, &bad, false)?;
        }
        for layout in ["empty", "references", "native_user", "native_service"] {
            let mut bad = value.clone();
            bad["group"][0]["ecspect"]["group"]["privilege_layout"] = json!(layout);
            check(plan, &bad, false)?;
        }
        for pointer in ["/group/9", "/group/0/id", "/entity/target/0"] {
            let mut bad = value.clone();
            bad["ecspect"]["target"]["classification_policy_group_link"][0]["group_ref"] =
                json!(pointer);
            check(plan, &bad, false)?;
        }
        let mut duplicate = value.clone();
        duplicate["ecspect"]["target"]["classification_policy_group_link"][1]["policy_ref"] =
            json!("/entity/target/0");
        check(plan, &duplicate, false)?;
        let mut anonymous = value.clone();
        anonymous["group"][0]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("group object".into()))?
            .remove("id");
        anonymous["group"][0]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("group object".into()))?
            .remove("name");
        check(plan, &anonymous, false)?;

        let mut standalone = value.clone();
        standalone["ecspect"]["target"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("target fixture".into()))?
            .remove("classification_policy_group_link");
        for role in ["api_group", "resource_group", "process_group", "proxy_pool"] {
            standalone["group"][0]["ecspect"]["context"]["role"] = json!(role);
            check(plan, &standalone, true)?;
        }
        for role in ["process_user_group", "accessor_membership"] {
            standalone["group"][0]["ecspect"]["context"]["role"] = json!(role);
            check(plan, &standalone, false)?;
        }
        standalone["group"][0]["ecspect"]["context"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("role fixture".into()))?
            .remove("role");
        check(plan, &standalone, false)?;

        // Existing native-user links still enforce their original owner and target.
        let mut reference = value.clone();
        reference["user"] =
            json!({"name":"owner","entity":{"attributes":{"permissions":["read"]}}});
        reference["group"][0]["ecspect"]["group"] = json!({
            "privilege_layout":"native_user", "privilege_refs":["/user/entity/attributes/permissions/0"],
            "permission_owner_ref":"/user"
        });
        check(plan, &reference, true)?;
        reference["group"][0]["ecspect"]["group"]["privileges"] = json!(["read"]);
        check(plan, &reference, false)?;
        let mut absent = value.clone();
        absent["group"][0]["ecspect"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("group context".into()))?
            .remove("group");
        check(plan, &absent, true)?;
        absent["group"][0]["ecspect"]["group"] = json!({"privilege_layout":"empty"});
        check(plan, &absent, true)?;
    }
    eprintln!("assertion_seconds={:.3}", start.elapsed().as_secs_f64());
    Ok(())
}

#[test]
fn other_group_schema_components_reject_unqualified_privileges() -> Result<(), Error> {
    use ecspect_core::evaluate;
    let (root, compiler) = group_component_compiler()?;
    for (module, member) in [
        ("events/identity/account_change/groups.ncl", "fields.group"),
        (
            "events/identity/entitlement_change/groups.ncl",
            "fields.group",
        ),
        ("events/identity/group_change/groups.ncl", "fields.group"),
        (
            "library/catalogue/discovery-bodies/admin_group_inventory/groups.ncl",
            "fields.group",
        ),
        (
            "library/catalogue/discovery-bodies/live_evidence/groups.ncl",
            "fields.group",
        ),
        ("events/identity/managed_entity/groups.ncl", "fields.group"),
        (
            "records/ai_operation_context_overlay/main.ncl",
            "schema.fields.group",
        ),
    ] {
        // Actual authored FieldRule; this component test makes no claim about class or relationship admission.
        let field = evaluate(&root.join("catalogue").join(module), Some(member))?;
        let plan = compiler.compile(serde_json::from_value(
            json!({"format_version":1,"fields":{"group":field}}),
        )?)?;
        for group in [
            json!({"id":"g"}),
            json!({"id":"g","ecspect":{"context":{"role":"process_user_group"}}}),
            json!({"id":"g","ecspect":{"context":{"role":"policy_group"},"group":{
                "privilege_layout":"native_user","permission_owner_ref":"/user","privilege_refs":[]
            }}}),
        ] {
            // This inventory requires exactly one principal group in addition to secondary roles.
            let secondary = module
                == "library/catalogue/discovery-bodies/admin_group_inventory/groups.ncl"
                && group.pointer("/ecspect/context/role").is_some();
            let original = if secondary {
                json!({"group":[{"id":"principal"},group]})
            } else {
                json!({"group":group})
            };
            let bytes = serde_json::to_vec(&original)?;
            let issues = plan.validate(&RawDocument::parse(&bytes)?);
            assert!(issues.is_empty(), "baseline {module}: {issues:?}");
            for privileges in [json!("read"), json!(["read"]), json!(["read", 3])] {
                let mut bad = original.clone();
                let target = if secondary {
                    &mut bad["group"][1]
                } else {
                    &mut bad["group"]
                };
                target["ecspect"]["group"]["privileges"] = privileges;
                let bytes = serde_json::to_vec(&bad)?;
                let issues = plan.validate(&RawDocument::parse(&bytes)?);
                assert!(
                    !issues.is_empty(),
                    "unqualified privileges accepted by {module}: {bad}"
                );
            }
        }
    }
    Ok(())
}

fn group_component_compiler() -> Result<(PathBuf, ecspect_core::validation::SchemaCompiler), Error>
{
    use ecspect_core::{evaluate, model::definitions::ObjectDef, validation::SchemaCompiler};
    use std::collections::BTreeMap;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut objects = BTreeMap::new();
    for module in [
        "native/group",
        "extensions/group_context",
        "extensions/group_details",
        "extensions/group_identity_metadata",
    ] {
        let object: ObjectDef = serde_json::from_value(evaluate(
            &root.join(format!("catalogue/objects/{module}/main.ncl")),
            None,
        )?)?;
        objects.insert(object.name.clone(), object);
    }
    let compiler = SchemaCompiler::new(objects)?;
    Ok((root, compiler))
}

#[test]
fn reported_api_group_has_no_intended_user_owner() -> Result<(), Error> {
    let (root, compiler) = group_component_compiler()?;
    let field = ecspect_core::evaluate(
        &root.join("catalogue/events/identity/account_change/groups.ncl"),
        Some("fields.group"),
    )?;
    let plan = compiler.compile(serde_json::from_value(
        json!({"format_version":1,"fields":{"group":field}}),
    )?)?;
    let mut event = json!({"group":{"name":"g","ecspect":{"context":{"role":"api_group"},
        "group":{"privilege_layout":"reported","privileges":["read"]}}}});
    let bytes = serde_json::to_vec(&event)?;
    assert!(plan.validate(&RawDocument::parse(&bytes)?).is_empty());
    event["group"]["ecspect"]["group"]["intended_user_ref"] = json!("/user");
    let bytes = serde_json::to_vec(&event)?;
    assert!(
        !plan.validate(&RawDocument::parse(&bytes)?).is_empty(),
        "reported privileges must not retain an intended user"
    );
    Ok(())
}
