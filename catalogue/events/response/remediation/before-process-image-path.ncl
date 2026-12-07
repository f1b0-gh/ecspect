let carrier = (import "../../../library/process-parent-pid-carrier.ncl") in
let prior = (import "before-direct-parent.ncl") in
let owner = prior.schema.fields.process in
let children = (std.record.remove "parent" owner.fields) & {parent = carrier.parent owner.fields.parent} in
let projected = (std.record.remove "fields" owner) & {fields = children} in
let replaced = (std.record.remove "process" prior.schema.fields) & {process = projected} in
(std.record.remove "schema" prior) & {schema = (std.record.remove "fields" prior.schema) & {fields = replaced}}
