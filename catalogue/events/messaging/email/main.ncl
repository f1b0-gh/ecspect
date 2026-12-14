let previous = (
let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
# Use the file-only record's typed reference in the Email event. The old
# untagged attachment remains valid alongside the explicit source_file role.
let event = import "./before-attachment-file-main.ncl" in
let record = import "../../../records/email_file_activity_source_roots/main.ncl" in
let attachment = record.schema.record_references.email_source_file_ref in
(std.record.remove "schema" event) & {
  schema = event.schema & {
    record_references.email_source_file_ref | force = attachment,
  },
}

) in
let extend = import "../../../library/reported-actor-device.ncl" in
extend true true previous

) in
let extend = import "../../../library/reported-scalar-fields.ncl" in
extend ["email_activity"] previous

) in
let extend = import "../../../library/reported-owned-objects.ncl" in
extend ["email"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition

) in
let extension = import "../../../library/email-source-direction-code.ncl" in
extension.event previous
