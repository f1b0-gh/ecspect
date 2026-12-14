let before = import "before-reported-target-user-main.ncl" in
let layout = import "../../../library/reported-target-user-layout.ncl" in
let location = import "../../../library/reported-target-user-location.ncl" in
(std.record.remove "schema" before) & {schema = layout.extend_schema (location.extend_schema (layout.extend_reported_body before.schema))}
