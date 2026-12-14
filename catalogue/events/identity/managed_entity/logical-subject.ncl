let local_children = # logical subject; class-local source facts and source-owned constraints.
{
  "fields" = {
    "event.ecspect.managed_entity.logical_group_ref" = {
      "cardinality" = "scalar",
      "required" = true,
    },
    "event.ecspect.managed_entity.original" = {
      "cardinality" = "scalar",
      "required" = true,
      "fields" = {
        "logical_group_subject" = {
          "cardinality" = "scalar",
          "required" = true,
          "allowed_values" = [true],
        },
      },
    },
    "entity.target" = {
      "cardinality" = "scalar_or_array",
      "fields" = {
        "ecspect.context.role" = {
          "cardinality" = "scalar",
        },
      },
      "variant" = {
        "field" = "ecspect.context.role",
        "required" = false,
        "untagged" = {},
        "cases" = {
          "admin_group" = {},
          "sensor" = {},
          "classification_policy" = {},
          "file_entity" = {},
          "signature_developer" = {},
          "certificate_identity" = {},
          "credential" = {},
          "ai_model" = {},
          "session" = {},
          "ai_agent" = {},
          "network_interface" = {},
          "peripheral" = {},
          "resource" = {},
          "databucket" = {},
          "database" = {},
          "data_table" = {},
          "iam_role" = {},
          "scim_resource" = {},
          "sso_resource" = {},
          "security_control_scan" = {},
          "application" = {},
          "script" = {},
          "observable_advisory" = {},
          "observable_endpoint" = {},
          "token" = {},
          "logical_group" = {},
        },
      },
      "variant_counts" = {
        "logical_group" = {
          "min" = 1,
          "max" = 1,
        },
      },
    },
  },
  "forbidden" = [
    "ecspect.target.entitlement.subject",
    "ecspect.target.credential_collection.refs",
    "event.ecspect.managed_entity.policy_ref",
  ],
}
 in
let rec admit = fun value =>
  if std.is_record value then
    let mapped = std.record.map (fun _ item => admit item) value in
    if std.record.has_field "fields" value && std.record.has_field "entity.target" value.fields && std.record.has_field "variant" value.fields."entity.target" && value.fields."entity.target".variant.field == "ecspect.context.role"
    then mapped & {fields."entity.target".variant.cases.logical_group_snapshot = {}} else mapped
  else if std.is_array value then std.array.map admit value else value
in admit local_children
