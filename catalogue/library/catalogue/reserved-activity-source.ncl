# Preserve the complete donor; only the selected source root adds obligations.
let c = import "../composition.ncl" in
let require = fun field => field & {required | force = true} in
let common = fun class_key body =>
  let source = body.fields."event.ecspect.source_schema" in
  let gap = body.fields."ecspect.normalization.unmapped" in
  (std.record.remove "fields" body) & {fields =
    (std.record.remove "event.ecspect.source_schema"
      (std.record.remove "ecspect.normalization.unmapped" body.fields)) & {
      "event.ecspect.source_schema" = (std.record.remove "fields" source) & {
        required = true,
        fields = source.fields & {classification = {cardinality = "scalar", required = true, fields = {
          schema_class = {cardinality = "scalar", required = true, allowed_values = [class_key]},
        }}},
      },
      "ecspect.normalization.unmapped" = gap & {required = true, min_items = 1},
    }}
in {
  select = common,
  authentication = fun body => common "authentication" body,
  user_management = fun body => common "user_management" body,
  role_management = fun body =>
    let selected = common "role_management" body in
    let roles = selected.fields."event.ecspect.role_relationships" in
    (std.record.remove "fields" selected) & {fields =
      (std.record.remove "event.ecspect.role_relationships" selected.fields) & {
        "event.ecspect.role_relationships" = (std.record.remove "fields" roles) & {
          required = true,
          fields = (std.record.remove "iam_role_ref" roles.fields) & {
            iam_role_ref = require roles.fields.iam_role_ref,
          },
        },
      }},
  kernel_activity = fun device body =>
    let selected = common "kernel_activity" body in
    let hosts = selected.fields."ecspect.target.host_observation" in
    (std.record.remove "fields" (std.record.remove "any_of"
      (std.record.remove "if_present" (std.record.remove "record_references" selected)))) & {
      fields = (std.record.remove "ecspect.target.host_observation"
        (std.record.remove "entity.name" (std.record.remove "ecspect.target.event.actor_observation_ref"
          (std.record.remove "ecspect.target.event.host_observation_ref" selected.fields)))) & {
        "entity.name" = require selected.fields."entity.name",
        "ecspect.target.event.actor_observation_ref" = {cardinality = "scalar", required = true},
        "ecspect.target.event.host_observation_ref" = {cardinality = "scalar", required = true},
        "ecspect.target.host_observation" = (std.record.remove "fields" hosts) & {
          fields = hosts.fields & {source_context = {cardinality = "scalar"}},
        },
      },
      any_of = [["entity.name", "entity.sub_type"], ["entity.name", "ecspect.target.kernel.unmapped_type_code"]],
      if_present = c.fields {retained = selected.if_present, source_device = {
        "ecspect.target.event.host_observation_ref" = {fields = device.fields},
      }},
      record_references = c.fields {retained = selected.record_references, source_device = device.record_references},
    },
}
