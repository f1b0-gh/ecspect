let prior = import "reported-iam-privilege-csv.ncl" in
let capability = "%{prior.owner.analysis}.%{prior.owner.service_field}.%{prior.owner.capability_field}" in
let row = {
  field = "permission_analysis_results[].service_privilege_analysis_list[].privilege_attack_info_list[].attack",
  target = "%{capability}.attack",
  predicate = {
    encoding = "owned_attack_capability",
    owner = "same_independently_identified_analysis_and_unique_service",
    construct = "same_service_with_absent_or_empty_capabilities",
    existing = "unique_match_of_reported_witnesses_in_original_and_staged_context",
    identities = ["tactic", "tactics", "technique", "sub_technique"],
    numeric_uid = "exact_signed_decimal",
    version = "framework_version",
    partial_object = true,
  },
} in
(std.record.remove "rows" prior) & {rows = prior.rows @ [row]}
