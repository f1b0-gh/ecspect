let existing = (
let before_whois = (
# Class metadata stays local; the complete unrefined body has one shared owner.
(import "metadata.ncl") & {
  schema = import "../../../library/catalogue/finding-body/main.ncl",
}
) in
let with_whois = before_whois & {schema = (import "../../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"} in
with_whois & {schema | force = (import "../../../library/whois-conditional-roles.ncl") with_whois.schema}
) in
let matched = import "../../../library/matched-indicator-malware.ncl" in
(std.record.remove "schema" existing) & {schema = existing.schema & matched}
