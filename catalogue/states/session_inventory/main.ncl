let definition = (
let previous = (
let previous = (
let base = import "main.before-reported-session-query.ncl" in
let overlays = import "../../library/reported-session-query-native-owner.ncl" in
(std.record.remove "schema" base) & {schema = overlays.inventory base.schema}

) in
let extend = import "../../library/reported-actor-device.ncl" in
extend true true previous
) in
let model = import "../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../library/reported-event-severity.ncl" in
admit definition
