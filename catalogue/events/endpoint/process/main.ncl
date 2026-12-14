(import "../../../library/process-container-privilege.ncl") (
let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (import "before-process-image-path.ncl") in
let with_image_path = (import "../../../library/process-container-image-path-carrier.ncl") in
(std.record.remove "schema" previous) & {schema = with_image_path previous.schema}

) in
let extend = import "../../../library/reported-source-records.ncl" in
extend ["module"] previous

) in
let extend = import "../../../library/reported-scalar-fields.ncl" in
extend ["process_activity"] previous

) in
let extend = import "../../../library/reported-class-codes.ncl" in
extend ["process_activity"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition
)
