# Expose one scalar owner for the existing Finding control list.
fun definition =>
let owner = "event.ecspect.finding_context" in
let leaf = "%{owner}.control_refs" in
let prior_schema = definition.schema in
let prior_fields = prior_schema.fields in
let prior_references = prior_schema.record_references in
let binding = prior_references.finding_reported_controls in
(std.record.remove "schema" definition) & {
  schema = (std.record.remove "fields" (std.record.remove "record_references" prior_schema)) & {
    fields = (std.record.remove leaf prior_fields) & {
      "%{owner}" = {
        cardinality = "scalar",
        fields = {control_refs = std.record.get leaf prior_fields},
      },
    },
    record_references = (std.record.remove "finding_reported_controls" prior_references) & {
      finding_reported_controls = (std.record.remove "source" binding) & {
        source = {root = owner, descend = [{field = "control_refs"}]},
      },
    },
  },
}
