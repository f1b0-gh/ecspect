let base = import "main.before-reported-session-query.ncl" in
let overlays = import "../../library/reported-session-query-native-owner.ncl" in
(std.record.remove "schema" base) & {schema = overlays.reserved base.schema}
