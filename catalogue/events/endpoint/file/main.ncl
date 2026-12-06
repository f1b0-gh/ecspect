let previous = (
let definition = (
let previous = (
let previous = (
let previous = (
let prior = import "before-reported-proxy-event-owners.ncl" in
let proxy = import "../../../library/reported-network-proxy-identity.ncl" in
let location = import "../../../library/reported-target-user-location.ncl" in
(std.record.remove "schema" prior) & {schema = location.extend_schema (proxy.schema prior.schema)}

) in
let extend = import "../../../library/reported-scalar-fields.ncl" in
extend ["file_activity"] previous

) in
let extend = import "../../../library/reported-observations.ncl" in
extend ["response"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition

) in
let routes = import "../../../library/reported-protocol-enum-labels.ncl" in
routes.add_label "smb" "share_type" previous
