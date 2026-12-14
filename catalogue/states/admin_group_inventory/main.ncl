let definition = (
let previous = (
let previous = (
let previous = (
let base = import "before-actor-legacy-main.ncl" in
let extend = import "../../library/actor-application-cohort.ncl" in
(std.record.remove "schema" base) & {schema = extend base.schema}

) in
let extend = import "../../library/reported-actor-device.ncl" in
extend true true previous

) in
let extend = import "../../library/reported-source-associations.ncl" in
extend ["query_info"] previous
) in
let model = import "../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../library/reported-event-severity.ncl" in
admit definition
