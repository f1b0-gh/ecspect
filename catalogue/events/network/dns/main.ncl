let previous = (
let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
let prior = import "before-reported-proxy-event-owners.ncl" in
let proxy = import "../../../library/reported-network-proxy-identity.ncl" in
let location = import "../../../library/reported-target-user-location.ncl" in
(std.record.remove "schema" prior) & {schema = location.extend_schema (proxy.schema prior.schema)}

) in
let extend = import "../../../library/reported-scalar-fields.ncl" in
extend ["dns_activity"] previous

) in
let extend = import "../../../library/reported-observations.ncl" in
extend ["query"] previous

) in
let extend = import "../../../library/reported-class-codes.ncl" in
extend ["dns_activity"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition

) in
let dns = (import "../../../library/dns-reported-response-label.ncl") previous in
let risk = import "../../../library/reported-finding-risk-score.ncl" in
std.record.remove "schema" dns & {schema = risk.extend dns.schema}
