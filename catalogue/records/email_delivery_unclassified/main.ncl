# Preserve independently reported email delivery facts without assigning an activity.
let prior = import "../unclassified/main.ncl" in
let summary = import "../../profiles/messaging/email_delivery/main.ncl" in
let composition = import "../../library/composition.ncl" in
(std.record.remove "schema" prior) & {
  schema = (std.record.remove "fields" prior.schema) & {
    fields = composition.fields { base = prior.schema.fields, facts = summary.schema.fields },
  },
}
