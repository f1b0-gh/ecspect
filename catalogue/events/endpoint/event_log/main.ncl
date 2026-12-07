let definition = (
let previous = (
let previous = (
let existing = (
let before_whois = (
let body = import "source-body.ncl" in
(import "metadata.ncl") & {schema = body}
) in before_whois & {schema = (import "../../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"}
) in
let matched = import "../../../library/matched-indicator-malware.ncl" in
(std.record.remove "schema" existing) & {schema = existing.schema & matched}

) in
let extend = import "../../../library/reported-scalar-fields.ncl" in
let classified = extend ["event_log_actvity"] previous in
(std.record.remove "schema" classified) & {
  schema = (std.record.remove "any_of" classified.schema) & {
    any_of = classified.schema.any_of @ [["event.ecspect.reported.event_log_actvity.log_type"]],
  },
}
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
