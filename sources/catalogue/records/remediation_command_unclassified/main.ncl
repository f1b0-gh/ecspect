# Keep a source-reported command identifier without inventing a classified activity.
let prior = import "../unclassified/main.ncl" in
let command_profile = import "../../profiles/response/remediation_command_context/main.ncl" in
let composition = import "../../library/composition.ncl" in
(std.record.remove "schema" prior) & {
  schema = (std.record.remove "fields" prior.schema) & {
    fields = composition.fields {
      base = prior.schema.fields,
      command = command_profile.schema.fields,
    },
  },
}
