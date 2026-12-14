let base = import "before-reported-proxy-fallback.ncl" in
let proxy = import "../../library/reported-network-proxy-identity.ncl" in
(std.record.remove "schema" base) & {schema = proxy.schema base.schema}
