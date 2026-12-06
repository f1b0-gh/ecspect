let reported = import "reported-iam-privilege-info-owner.ncl" in
let identity = import "reported-iam-analysis-identity.ncl" in
let placement = reported.owner in
let facts = reported.privilege in
let parent_path = std.string.join "[]." reported.source_path in
let pool = placement.privilege_pool in
let cap = "%{placement.analysis}.%{placement.service_field}.%{placement.capability_field}" in
let row = fun member destination condition => {
  field = if member == "" then parent_path else "%{parent_path}[].%{member}",
  target = destination,
  predicate = condition,
} in
{
  source = reported.source,
  owner = placement,
  analysis_identity = identity,
  links = [
    "%{cap}.%{placement.privilege_field}",
    "%{placement.analysis}.%{identity.source_grants.owning_refs}",
    "%{pool}.binding",
    "%{pool}.%{facts.name.owner_field}",
    "%{pool}.%{facts.name.reference}",
    "%{identity.native.policy_link}.%{identity.native.policy_reference}",
    "%{identity.native.policy_link}.%{identity.native.result_reference}",
  ],
  rows = [
    row "" "%{cap}.%{placement.privilege_field}" {
      encoding = "ordered_privilege_references",
      binding = placement.privilege_binding,
      source_order = placement.source_order,
      empty = placement.empty_collection,
      duplicate_values = "distinct_reported_occurrences",
      matched_capability = "same_scope_and_exact_reported_attack_witnesses",
      partial_object = true,
    },
    row facts.name.source "%{pool}.%{facts.name.reference}" {
      encoding = "exact_permission_name_reference",
      owner = facts.name.owner_field,
      selection = facts.name.selection,
      analysis_scope = identity.native.grant_binding,
    },
    row facts.classification.source "%{pool}.%{facts.classification.known_field}" {
      encoding = "known_operation",
      known = facts.classification.known,
    },
    row facts.classification.source "%{pool}.%{facts.classification.reserved_field}" {
      encoding = "reserved_operation_code",
      reserved = facts.classification.reserved,
      target_representation = "decimal_keyword",
    },
    row facts.classification.label.source "%{pool}.%{facts.classification.label.target}" {
      encoding = "exact_reported_text",
      label_only_does_not_infer_code = true,
    },
    row facts.status.source "%{pool}.%{facts.status.target}" {
      encoding = "exact_reported_boolean",
    },
    row facts.last_used.epoch.source "%{pool}.%{facts.last_used.epoch.target}" {
      encoding = facts.last_used.encoding,
      representation = "epoch_milliseconds",
      supplied_only = true,
      other_representation = facts.last_used.datetime.source,
    },
    row facts.last_used.datetime.source "%{pool}.%{facts.last_used.datetime.target}" {
      encoding = facts.last_used.encoding,
      representation = "reported_datetime_text",
      supplied_only = true,
      other_representation = facts.last_used.epoch.source,
    },
  ],
}
