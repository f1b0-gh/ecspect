# Keep a reported share deadline on an unclassified event.
let prior = import "../unclassified/main.ncl" in
let share = import "../../profiles/data/file_share_expiration/main.ncl" in
let composition = import "../../library/composition.ncl" in
(std.record.remove "schema" prior) & {
  schema = (std.record.remove "fields" prior.schema) & {
    fields = composition.fields { base = prior.schema.fields, expiration = share.schema.fields },
  },
}
