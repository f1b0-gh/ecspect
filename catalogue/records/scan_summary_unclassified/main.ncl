# Preserve independently reported scan facts without assigning an activity.
let prior = import "../unclassified/main.ncl" in
let summary = import "../../profiles/findings/scan_summary/main.ncl" in
let composition = import "../../library/composition.ncl" in
(std.record.remove "schema" prior) & {
  schema = (std.record.remove "fields" prior.schema) & {
    fields = composition.fields { base = prior.schema.fields, facts = summary.schema.fields },
  },
}
