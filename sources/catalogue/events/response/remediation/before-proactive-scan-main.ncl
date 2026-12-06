let base = import "before-endpointless-main.ncl" in
let project = import "../../../library/endpointless-selection.ncl" in
(std.record.remove "schema" base) & {schema = project "event" base.schema}
