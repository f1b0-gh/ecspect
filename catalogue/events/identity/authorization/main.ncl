let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let prior = import "before-reported-proxy-event-owners.ncl" in
let proxy = import "../../../library/reported-network-proxy-identity.ncl" in
let location = import "../../../library/reported-target-user-location.ncl" in
(std.record.remove "schema" prior) & {schema = location.extend_schema (proxy.schema prior.schema)}

) in
let extend = import "../../../library/network-file-reported-message-context.ncl" in
extend previous

) in
let operation = import "../../../library/network-file-reported-context.ncl" in
let tls = import "../../../library/network-file-reported-tls.ncl" in
tls (operation.extend_identity_schema previous)

) in
let extend = import "../../../library/reported-metadata-reporter.ncl" in
extend previous

) in
let extend = import "../../../library/reported-actor-device.ncl" in
extend true true previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
