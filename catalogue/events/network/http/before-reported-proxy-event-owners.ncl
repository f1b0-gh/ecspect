let base = import "before-event-request-main.ncl" in
let candidate = import "../../../library/http-event-request-layout.ncl" in
(std.record.remove "schema" base) & {schema = candidate.extend_schema base.schema}
