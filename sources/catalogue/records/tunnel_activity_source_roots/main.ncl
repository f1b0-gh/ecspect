let before = (import "main.before-reported-tunnel-interface.ncl") in
let label_rule = (import "../../library/reported-interface-type-label.ncl") in
(std.record.remove "schema" before) & {schema = label_rule.schema before.schema}
