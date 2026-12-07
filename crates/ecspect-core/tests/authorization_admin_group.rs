//! Native policy groups retain reported privileges without changing other roles.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{env, path::PathBuf};

fn admitted(plan: &ValidationPlan, value: &Value) -> Result<bool, Error> {
    Ok(plan
        .validate_raw(&serde_json::to_vec(value)?)?
        .structure_valid())
}

#[test]
fn admin_policy_groups_accept_reported_privileges_without_weakening_other_roles()
-> Result<(), Error> {
    let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = env::var_os("ECSPECT_AUTHORIZATION_SCHEMA_ROOT")
        .map(PathBuf::from)
        .unwrap_or(repository);
    let plan = ValidationPlan::compile(
        &Catalogue::load(&root)?,
        &Selection::State {
            definition: "states/admin_group_inventory".into(),
        },
    )?;
    let contexts: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/whois/class-contexts.json"
    ))?;
    let context = contexts["groups"]
        .as_array()
        .and_then(|groups| {
            groups
                .iter()
                .find(|g| g["id"] == "ocsf.admin_group_query.whois.admin_group_inventory")
        })
        .and_then(|g| g["cases"].as_array())
        .and_then(|cases| cases.iter().find(|c| c["activity"] == 1))
        .map(|case| case["context"].clone())
        .ok_or_else(|| Error::Invalid("independent admin context missing".into()))?;
    assert!(
        admitted(&plan, &context)?,
        "original scalar subject must remain valid"
    );
    let fixture: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/conversion/authorization/fixture.json"
    ))?;
    let expected = &fixture["expected_full"];
    let mut full = context.clone();
    full["group"] = json!([context["group"], expected["group"][0], expected["group"][1]]);
    full["entity"] = expected["entity"].clone();
    full["event"]["ecspect"] = expected["event"]["ecspect"].clone();
    let mut links = expected["ecspect"]["target"]["classification_policy_group_link"].clone();
    links[0]["group_ref"] = json!("/group/1");
    links[1]["group_ref"] = json!("/group/2");
    full["ecspect"]["target"]["classification_policy_group_link"] = links;
    let report = plan.validate_raw(&serde_json::to_vec(&full)?)?;
    assert!(
        report.structure_valid(),
        "reported policy groups must validate: {}",
        serde_json::to_string(&report)?
    );

    let group = json!({"id":"reported-group","ecspect":{"context":{"role":"policy_group"},"group":{"privilege_layout":"reported","privileges":["read","read","write"]}}});
    let with_group = |group: &Value| {
        let mut candidate = context.clone();
        candidate["group"] = json!([context["group"], group]);
        candidate
    };
    for role in ["policy_group", "proxy_pool"] {
        for privileges in [json!([]), json!(["read", "read", "write"])] {
            let mut valid = group.clone();
            valid["ecspect"]["context"]["role"] = json!(role);
            valid["ecspect"]["group"]["privileges"] = privileges;
            assert!(
                admitted(&plan, &with_group(&valid))?,
                "reported {role} group refused"
            );
        }
    }
    for role in [
        "subject_group",
        "process_group",
        "process_user_group",
        "api_group",
    ] {
        let mut invalid = group.clone();
        invalid["ecspect"]["context"]["role"] = json!(role);
        let candidate = if role == "subject_group" {
            let mut single = context.clone();
            single["group"] = invalid;
            single
        } else {
            with_group(&invalid)
        };
        assert!(
            !admitted(&plan, &candidate)?,
            "reported privileges escaped policy/proxy scope: {role}"
        );
    }
    let mut untagged = group.clone();
    untagged["ecspect"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("fixture object missing".into()))?
        .remove("context");
    let mut single_untagged = context.clone();
    single_untagged["group"] = untagged;
    assert!(
        !admitted(&plan, &single_untagged)?,
        "reported privileges accepted for untagged subject"
    );
    for privileges in [
        Value::Null,
        json!("read"),
        json!([7]),
        json!(["read", false]),
    ] {
        let mut invalid = group.clone();
        invalid["ecspect"]["group"]["privileges"] = privileges;
        assert!(
            !admitted(&plan, &with_group(&invalid))?,
            "wrong privilege shape accepted"
        );
    }
    for (field, value) in [
        ("privilege_refs", json!([])),
        ("permission_owner_ref", json!("/user")),
        ("primary_subject_ref", json!("/group/0")),
        ("type_ref", json!("/entity/sub_type/0")),
        ("intended_user_ref", json!("/user")),
    ] {
        let mut invalid = group.clone();
        invalid["ecspect"]["group"][field] = value;
        assert!(
            !admitted(&plan, &with_group(&invalid))?,
            "reported privileges mixed with {field}"
        );
    }
    for layout in ["empty", "references", "native_user", "unrecognized"] {
        let mut invalid = group.clone();
        invalid["ecspect"]["group"]["privilege_layout"] = json!(layout);
        assert!(
            !admitted(&plan, &with_group(&invalid))?,
            "privileges accepted under {layout}"
        );
    }
    for role in ["policy_group", "process_group", "subject_group"] {
        for layout in ["empty", "references"] {
            let legacy = json!({"id":"legacy-group","ecspect":{"context":{"role":role},"group":{"privilege_layout":layout}}});
            // A second subject is independently forbidden by the native presence limit.
            let candidate = if role == "subject_group" {
                let mut c = context.clone();
                c["group"] = legacy;
                c
            } else {
                with_group(&legacy)
            };
            assert!(
                admitted(&plan, &candidate)?,
                "existing {role}/{layout} contract changed"
            );
        }
    }
    Ok(())
}
