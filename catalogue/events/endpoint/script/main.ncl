let definition = (
let previous = (
let previous = (
(import "../../../library/reported-script-presence.ncl") (import "main.before-fresh-presence.ncl")

) in
let extend = import "../../../library/reported-source-associations.ncl" in
extend ["script"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
