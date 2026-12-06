# Device-local group definitions reuse the qualified agent-policy group body.
# Attachment does not confer administrative or action-target semantics.
let existing = import "agent-policy-groups.ncl" in
let selections = import "../owned-group-organization-selection.ncl" in
let c = import "../composition.ncl" in
let body = existing.body & {
  dependent_any_of | force = existing.body.dependent_any_of & {
    desired_numeric_identifier | force = [["desired_identifier"], ["uid_ref"]],
  },
} in
let references = fun slot =>
  c.fields (std.record.map (fun name rule =>
    let source_group = std.array.at 3 rule.source.descend in
    let native_target = if rule.target.root == "group"
      then rule.target & { variant | force = "requested_device_group" }
      else rule.target in
    let rebased = rule & {
      source | force = rule.source & {
        descend | force = [
          {field = "desired_device"},
          source_group & {field | force = slot},
          std.array.at 4 rule.source.descend,
        ],
      },
      target | force = native_target,
    } & (if std.record.has_field "within" rule then {
      within | force = rule.within & {depth | force = 2},
    } else {}) in
    let selected_roles =
      if name == "requested_policy_group_administrative_uid_ref" then selections.group_uid
      else if name == "requested_policy_group_administrative_alternate_uid_ref" then selections.group_alternate_uid
      else if name == "requested_policy_group_administrative_numeric_uid_ref" then selections.group_numeric_uid
      else [] in
    {"%{slot}_%{name}" = rebased} &
      (if std.array.length selected_roles == 0 then {} else {
        "%{slot}_%{name}_source_role" = (std.record.remove "target" (std.record.remove "within" rebased)) & {
          target = if std.record.has_field "predicates" native_target
            then std.record.remove "predicates" native_target else native_target,
          within = {
            kind = "source_ancestor_selection",
            field = "native_ref",
            depth = 2,
            cases = selected_roles,
          },
        },
      })
  ) existing.record_references)
in
{
  groups_body = body & {cardinality | force = "array"},
  pool_body = body,
  record_references = c.fields {
    groups = references "desired_groups",
    pool = references "desired_pool",
  },
  definition = fun definition_name slot => {
    name = definition_name,
    instantiated_as = slot,
    within = ["managed_entity_source_context", "managed_user_updated_parent", "managed_device_request"],
    roles = ["target"],
    state_graph = false,
    fields = std.array.map (fun leaf => {
      path = "event.ecspect.managed_entity.updated.desired_device.%{slot}.%{leaf}",
      type = if leaf == "desired_numeric_identifier" then "long" else "keyword",
    }) (std.record.fields body.fields),
  },
}
