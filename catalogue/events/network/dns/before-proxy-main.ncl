let existing = (
let prior = (
let before_whois = (
let body = import "source-body.ncl" in
(import "metadata.ncl") & {schema = body}
) in before_whois & {schema = (import "../../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"}

) in
(std.record.remove "schema" prior) & {schema=(import "../../../library/network-connection-selection.ncl") ((import "../../../library/network-connection-carrier.ncl") prior.schema)}
) in
let matched = import "../../../library/matched-indicator-malware.ncl" in
(std.record.remove "schema" existing) & {schema = existing.schema & matched}
