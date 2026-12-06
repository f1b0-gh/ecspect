let base = import "before-actor-legacy-main.ncl" in
let extend = import "../../library/actor-application-cohort.ncl" in
(std.record.remove "schema" base) & {schema = extend base.schema}
