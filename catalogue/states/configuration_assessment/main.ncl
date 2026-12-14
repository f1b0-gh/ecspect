let definition = (
let previous = (
let previous = (
let base = import "before-combined-device.ncl" in
let combine = import "../../library/config-state-device-layout.ncl" in
let label = import "../../library/reported-device-type-label.ncl" in
let imei = import "../../library/reported-device-imei.ncl" in
let layout = combine label imei in
(std.record.remove "schema" base) & {schema = layout.extend_schema (base.schema & (import "../../library/reported-device-group-qualification.ncl"))}

) in
let extend = import "../../library/reported-actor-device.ncl" in
extend true false previous
) in
let model = import "../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../library/reported-event-severity.ncl" in
admit definition
