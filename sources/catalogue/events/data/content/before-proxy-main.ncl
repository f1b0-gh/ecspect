let existing = (
let prior = (
let before_whois = (
(import "metadata.ncl") & {schema = import "source-body.ncl"}
) in before_whois & {schema = (import "../../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"}

) in
(std.record.remove "schema" prior) & {schema=(import "../../../library/network-connection-selection.ncl") ((import "../../../library/network-connection-carrier.ncl") prior.schema)}
) in
let matched = import "../../../library/matched-indicator-malware.ncl" in
(std.record.remove "schema" existing) & {schema = existing.schema & matched}
