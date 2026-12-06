let definition = (
let previous = (
let previous = (
let previous = (
let base = import "before-event-request-main.ncl" in
let candidate = import "../../../library/http-event-request-shared-layout.ncl" in
(std.record.remove "schema" base) & {schema = candidate.extend_schema base.schema}

) in
let extend = import "../../../library/reported-source-records.ncl" in
extend ["certificate","logon_process","service","session"] previous

) in
let extend = import "../../../library/reported-observations.ncl" in
extend ["auth_factors"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
