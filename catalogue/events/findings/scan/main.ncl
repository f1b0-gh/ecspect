let definition = (
let previous = (
let previous = (
let existing = (
let before_whois = (
# Class metadata stays local; the complete unrefined body has one shared owner.
(import "metadata.ncl") & {
  schema = import "../../../library/catalogue/scan-body/main.ncl",
}
) in before_whois & {schema = (import "../../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"}
) in
let matched = import "../../../library/matched-indicator-malware.ncl" in
(std.record.remove "schema" existing) & {schema = existing.schema & matched}

) in
let extend = import "../../../library/reported-scalar-fields.ncl" in
extend ["scan_activity"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
