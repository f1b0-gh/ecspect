let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let base = import "before-event-request-main.ncl" in
let candidate = import "../../../library/http-event-request-shared-layout.ncl" in
(std.record.remove "schema" base) & {schema = candidate.extend_schema base.schema}

) in
let extend = import "../../../library/reported-databucket-relationships.ncl" in
extend previous

) in
let extend = import "../../../library/reported-source-details.ncl" in
extend ["database"] previous

) in
let extend = import "../../../library/reported-source-records.ncl" in
extend ["table"] previous

) in
let extend = import "../../../library/reported-scalar-fields.ncl" in
extend ["datastore_activity"] previous

) in
let extend = import "../../../library/reported-class-codes.ncl" in
extend ["datastore_activity"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
