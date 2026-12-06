let carrier = (import "../../../library/process-parentage-carrier.ncl") in
let prior = (import "before-process-parentage.ncl") in
let owner = prior.schema.fields.process in
let extended = (std.record.remove "fields" owner) & {fields = owner.fields & carrier.owner_fields} in
let replaced = (std.record.remove "process" prior.schema.fields) & {process = extended} in
(std.record.remove "schema" prior) & {
  schema = (std.record.remove "fields" prior.schema) & {fields = replaced},
}
