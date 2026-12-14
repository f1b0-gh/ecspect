let definition = (
let previous = (
let previous = (
let previous = (
let existing = (
let before_whois = (
(import "metadata.ncl") & {schema = import "source-body.ncl"}
) in before_whois & {schema = (import "../../../library/whois-projection.ncl") before_whois.schema.fields."entity.target"}
) in
let matched = import "../../../library/matched-indicator-malware.ncl" in
(std.record.remove "schema" existing) & {schema = existing.schema & matched}

) in
let extend = import "../../../library/reported-source-records.ncl" in
extend ["resources","trace"] previous

) in
let extend = import "../../../library/reported-source-associations.ncl" in
extend ["resources"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
