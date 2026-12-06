//! Independent contexts and route expectations; never read the conversion declarations.
use super::*;

const CASES: &[(&str, u64, &str)] = &[
    (
        "account_change",
        3001,
        "1:account_change/create,2:account_change/enable,3:account_change/password_change,4:account_change/password_reset,5:account_change/disable,6:account_change/delete,7:entitlement_change/policy_attach,8:entitlement_change/policy_detach,9:account_change/lock,10:account_change/mfa_enable,11:account_change/mfa_disable,12:account_change/unlock",
    ),
    (
        "authorize_session",
        3003,
        "1:session/privilege_assign,2:session/group_assign,3:session/role_assign",
    ),
    (
        "entity_management",
        3004,
        "1:managed_entity/create,2:managed_entity/read,3:managed_entity/update,4:managed_entity/delete,5:managed_entity/move,6:managed_entity/enroll,7:managed_entity/unenroll,8:managed_entity/enable,9:managed_entity/disable,10:managed_entity/activate,11:managed_entity/deactivate,12:managed_entity/suspend,13:managed_entity/resume",
    ),
    (
        "group_management",
        3006,
        "1:entitlement_change/grant,2:entitlement_change/revoke,3:group_change/member_add,4:group_change/member_remove,5:group_change/delete,6:group_change/create,7:group_change/subgroup_add,8:group_change/subgroup_remove,9:group_change/attribute_change,10:entitlement_change/policy_attach,11:entitlement_change/policy_detach,12:entitlement_change/role_assign,13:entitlement_change/role_unassign",
    ),
    (
        "role_management",
        3008,
        "1:managed_entity/create,2:managed_entity/update,3:managed_entity/delete,4:entitlement_change/grant,5:entitlement_change/revoke,6:entitlement_change/scope_change,7:entitlement_change/scope_change,8:entitlement_change/policy_attach,9:entitlement_change/policy_detach,10:credential_change/programmatic_add,11:credential_change/programmatic_remove",
    ),
    (
        "user_access",
        3005,
        "1:entitlement_change/grant,2:entitlement_change/revoke,3:entitlement_change/role_assign,4:entitlement_change/role_unassign",
    ),
    (
        "user_management",
        3007,
        "1:account_change/create,2:account_change/attribute_change,3:account_change/delete,4:account_change/enable,5:account_change/disable,6:account_change/lock,7:account_change/unlock,8:account_change/password_change,9:account_change/password_reset,10:entitlement_change/policy_attach,11:entitlement_change/policy_detach,12:account_change/mfa_enable,13:account_change/mfa_disable,14:entitlement_change/grant,15:entitlement_change/revoke,16:entitlement_change/role_assign,17:entitlement_change/role_unassign,18:credential_change/programmatic_add,19:credential_change/programmatic_remove",
    ),
    (
        "web_resource_access_activity",
        6004,
        "1:authorization/access_grant,2:authorization/access_deny,3:authorization/access_revoke,4:authorization/access_error",
    ),
];

fn base(activity: u64, class: &str, action: &str) -> Value {
    let mut v = json!({"@timestamp":"2026-11-20T12:00:00Z",
        "event":{"kind":"event","dataset":"qualification.original_size.identity"}});
    if matches!(activity, 0 | 99) {
        v["ecspect"]["normalization"]["unmapped"] = json!([{
            "source_field":"activity_id", "reason":if activity == 0 {"unknown_value"} else {"unsupported"}
        }]);
        return v;
    }
    v["ecspect"] = json!({"class":class,"activity":action});
    v["event"]["category"] = json!([if class == "session" { "session" } else { "iam" }]);
    match class {
        "account_change" | "session" => {
            v["user"]["target"] = json!({"name":"independently-qualified-subject"})
        }
        "group_change" => v["group"] = json!({"name":"independently-qualified-group"}),
        "entitlement_change" => {
            v["user"]["target"] = json!({"name":"independently-qualified-grantee"});
            v["rule"] = json!({"name":"independently-qualified-policy"});
        }
        "credential_change" => {
            v["entity"] = json!({"id":"independently-qualified-entity",
                "target":[{"name":"independently-qualified-target"}]});
        }
        "managed_entity" | "authorization" => {
            v["entity"]["target"] = json!([{"name":"independently-qualified-target"}]);
        }
        _ => {}
    }
    v
}

fn independent_context(_source: &str, activity: u64, class: &str, action: &str) -> Value {
    base(activity, class, action)
}
fn invalid_contexts(
    _source: &str,
    _activity: u64,
    class: &str,
    base: &Value,
) -> Result<Vec<(Value, &'static str)>, Error> {
    if class != "credential_change" {
        return Ok(Vec::new());
    }
    let mut bad = base.clone();
    bad["entity"]
        .as_object_mut()
        .ok_or_else(|| Error::Invalid("test entity".into()))?
        .remove("id");
    Ok(vec![(bad, "target_invalid")])
}
fn expected_extra(source: &str) -> usize {
    if matches!(source, "role_management" | "user_management") {
        2
    } else {
        0
    }
}
#[test]
#[ignore = "explicit maintained identity size campaign; bounded independent witnesses"]
fn maintained_identity_original_size_routes_and_independent_expected_contexts() -> Result<(), Error>
{
    super::original_size_cases::run(
        CASES,
        "ECSPECT_IDENTITY_SIZE_CLASS",
        "ECSPECT_IDENTITY_SIZE_WITNESS",
        independent_context,
        invalid_contexts,
        expected_extra,
    )
}

#[test]
#[ignore = "maintained unmapped campaign with independent contexts and explicit root"]
fn maintained_identity_unmapped_routes_and_contexts() -> Result<(), Error> {
    super::unmapped_family::run_events(
        "identity",
        CASES,
        independent_context,
        invalid_contexts,
        expected_extra,
    )
}

#[test]
#[ignore = "maintained count campaign with independent contexts and explicit root"]
fn maintained_identity_count_routes_and_contexts() -> Result<(), Error> {
    super::count_family::run_events(
        "identity",
        CASES,
        independent_context,
        invalid_contexts,
        expected_extra,
    )
}
