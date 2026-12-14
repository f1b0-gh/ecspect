let before = (import "main.before-reported-dhcp-relay.ncl") in
let relay = (import "../../library/reported-dhcp-relay-owner.ncl") in
let label_rule = (import "../../library/reported-interface-type-label.ncl") in
(std.record.remove "schema" before) & {schema = label_rule.schema (relay.reserved before.schema)}
