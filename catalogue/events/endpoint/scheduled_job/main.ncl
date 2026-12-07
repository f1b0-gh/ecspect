let definition = (
let previous = (
let base = import "main.before-reported-job-subject.ncl" in
let extend = import "../../../library/reported-job-subject-owner.ncl" in
(std.record.remove "schema" base) & {schema = extend base.schema}
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
