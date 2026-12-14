let definition = (
let previous = (
let previous = (
let base = import "before-event-request-main.ncl" in
let candidate = import "../../../library/http-event-request-shared-layout.ncl" in
(std.record.remove "schema" base) & {schema = candidate.extend_schema base.schema}

) in
let extend = import "../../../library/reported-identity-roles.ncl" in
extend ["iam_roles","policies","user","users"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
