let base = import "before-proxy-main.ncl" in
let proxy = import "../../../library/proxy-native-candidate.ncl" in
(std.record.remove "schema" base) & {schema = proxy.extend base.schema}
