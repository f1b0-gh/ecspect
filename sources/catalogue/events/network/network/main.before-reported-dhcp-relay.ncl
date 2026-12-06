let base = import "before-reported-proxy-identity.ncl" in (std.record.remove "schema" base) & {schema = ((import "../../../library/reported-network-proxy-identity.ncl").schema) base.schema}
