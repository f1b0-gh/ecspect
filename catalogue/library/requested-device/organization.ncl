# Preserve the same five organization/OU source slots as the requested-user body.
# Each actual owner still needs its independently qualified organization/OU role.
let existing = import "../../events/identity/managed_entity/users/requested-associations.ncl" in
let c = import "../composition.ncl" in
let original = existing.fields.requested_organization in
let organization_body = original & {
  fields | force = original.fields & {
    desired_numeric_uid = {
      cardinality = "scalar",
      minimum = -9223372036854775808,
      maximum = 9223372036854775807,
    },
  },
} in
{
  body = organization_body,
  record_references = c.fields (std.record.map (fun name rule =>
    if std.array.elem name [
      "prospective_organization_current_organization_ref",
      "prospective_organization_current_ou_ref",
      "prospective_org_current_name_ref",
      "prospective_org_current_uid_ref",
      "prospective_org_current_numeric_uid_ref",
      "prospective_org_current_ou_name_ref",
      "prospective_org_current_ou_uid_ref",
      "prospective_org_current_numeric_uid_ref_selection",
      "prospective_org_current_uid_ref_selection",
    ] then {
      "requested_device_%{name}" = rule & {
        source | force = {
          root = "event.ecspect.managed_entity.updated",
          descend = [
            {field = "desired_device"},
            {field = "desired_organization"},
            std.array.at 2 rule.source.descend,
          ],
        },
      },
    } else {}
  ) existing.record_references),
  definition = {
    name = "managed_device_requested_organization",
    instantiated_as = "desired_organization",
    within = ["managed_entity_source_context", "managed_user_updated_parent", "managed_device_request"],
    roles = ["target"],
    state_graph = false,
    fields = std.array.map (fun leaf => {
      path = "event.ecspect.managed_entity.updated.desired_device.desired_organization.%{leaf}",
      type = if leaf == "desired_numeric_uid" then "long" else "keyword",
    }) (std.record.fields organization_body.fields),
  },
}
