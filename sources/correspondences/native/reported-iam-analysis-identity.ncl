let privilege = import "reported-iam-privilege-info-owner.ncl" in
{
  source = privilege.source,
  source_results = std.array.first privilege.source_path,
  source_policy = {
    field = "policy",
    witnesses = {uid = "id", name = "name", uid_numeric = "raw.uid_numeric"},
  },
  source_grants = {
    field = "granted_privileges",
    owning_refs = "grant_refs",
    compare = "ordered_exact_text",
    requires_nonempty_without_policy = true,
  },
  native = {
    result = privilege.owner.analysis,
    policy_link = "event.ecspect.permission_policy_link",
    policy_role = "iam_permission_policy",
    result_reference = "permission_ref",
    policy_reference = "policy_ref",
    grant_binding = "permission_analysis_grants",
    grant_pool = privilege.owner.privilege_pool,
    grant_value_reference = "value_ref",
    selection = "unique_same_occurrence_original_and_staged",
  },
}
