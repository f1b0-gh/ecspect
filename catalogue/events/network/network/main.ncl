let previous = (
let previous = (
let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
let before = (import "main.before-reported-dhcp-relay.ncl") in
let relay = (import "../../../library/reported-dhcp-relay-owner.ncl") in
let label_rule = (import "../../../library/reported-interface-type-label.ncl") in
(std.record.remove "schema" before) & {schema = label_rule.schema (relay.event before.schema)}

) in
let extend = import "../../../library/reported-identity-roles.ncl" in
extend ["user"] previous

) in
let extend = import "../../../library/reported-source-records.ncl" in
extend ["session","url"] previous

) in
let extend = import "../../../library/reported-scalar-fields.ncl" in
extend ["rdp_activity","tunnel_activity"] previous

) in
let extend = import "../../../library/reported-observations.ncl" in
extend ["keyboard_info","remote_display","request","response"] previous

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition

) in
let routes = import "../../../library/reported-protocol-enum-labels.ncl" in
routes.add_label "ntp" "stratum" previous

) in
let routes = import "../../../library/reported-protocol-enum-labels.ncl" in
routes.add_label "ssh" "authentication_type" previous
