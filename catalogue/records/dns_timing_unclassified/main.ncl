# Unclassified events may carry reported DNS times without a guessed activity.
let prior = import "../unclassified/main.ncl" in
let timing = import "../../profiles/network/dns_timing/main.ncl" in
let composition = import "../../library/composition.ncl" in
(std.record.remove "schema" prior) & {
  schema = (std.record.remove "fields" prior.schema) & {
    fields = composition.fields { base = prior.schema.fields, timestamps = timing.schema.fields },
  },
}
