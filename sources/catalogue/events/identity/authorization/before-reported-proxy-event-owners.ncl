let base = import "before-proxy-main.ncl" in
let proxy = import "../../../library/proxy-web-authorization-selection.ncl" in
(std.record.remove "schema" base) & {schema = proxy base.schema}
