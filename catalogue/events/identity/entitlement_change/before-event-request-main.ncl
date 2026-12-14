let existing = (
let before_whois = (
let body = import "source-body.ncl" in
(import "metadata.ncl") & {schema = body}
) in
let with_whois = before_whois & {schema = (import "../../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"} in
with_whois & {schema | force = (import "../../../library/whois-conditional-roles.ncl") with_whois.schema}
) in
let matched = import "../../../library/matched-indicator-malware.ncl" in
(std.record.remove "schema" existing) & {schema = existing.schema & matched}
