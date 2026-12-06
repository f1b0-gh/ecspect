let definition = (
let previous = (
let previous = (
# A File Query can report any filesystem entry kind. Extend only the explicit
# source_file occurrence, retaining the inventory's other roles and conditions.
let inventory = import "before-reported-file-kind-main.ncl" in
let activity = import "../../events/endpoint/file/main.ncl" in
let file = inventory.schema.fields.file in
let report_kind = activity.schema.fields.file.variant.cases.source_file in
let reported = file.variant.cases.source_file & {
  fields.type | force = report_kind.fields.type,
  variant | force = report_kind.variant,
} in
(std.record.remove "schema" inventory) & {
  schema = (std.record.remove "fields" inventory.schema) & {
    fields = inventory.schema.fields & {
      file.variant.cases.source_file | force = reported,
    },
  },
}

) in
let extend = import "../../library/reported-actor-device.ncl" in
extend true true previous
) in
let model = import "../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../library/reported-event-severity.ncl" in
admit definition
