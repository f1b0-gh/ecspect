# The service analysis and ATT&CK capability retain their own occurrences.
let context = import "iam_analysis_finding_whois.ncl" in
let analysis_root = "event.ecspect.permission_analysis" in
let permissions = "event.ecspect.analyzed_permissions" in
{
  source = context.source,
  routes = context.routes,
  source_path = [
    "permission_analysis_results",
    "service_privilege_analysis_list",
    "privilege_attack_info_list",
    "privilege_info_list",
  ],
  owner = {
    analysis = analysis_root,
    service_field = "service_analysis",
    capability_field = "attack_capabilities",
    privilege_field = "privilege_refs",
    privilege_binding = "permission_capability_privileges",
    privilege_pool = permissions,
    source_order = "preserved_within_each_capability",
    empty_collection = "explicit_empty_references",
  },
  privilege = {
    name = {
      source = "name",
      owner_field = "owner_ref",
      reference = "value_ref",
      selection = "unique_exact_permission_on_the_independently_identified_native_owner",
    },
    classification = {
      source = "type_id",
      label = {source = "type", target = "type_label"},
      known = {"1" = "read", "2" = "write", "3" = "execute"},
      known_field = "operation_type",
      reserved = ["0", "99"],
      reserved_field = "unmapped_type_code",
    },
    status = {source = "is_unused", target = "is_unused"},
    last_used = {
      epoch = {source = "last_used_time", target = "last_used_time_millis"},
      datetime = {source = "last_used_time_dt", target = "last_used_time_dt"},
      encoding = "exact_millisecond_pair",
    },
  },
}
