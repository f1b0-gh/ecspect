# Select the existing connection observation and owner role for network events.
# The observation/session constraints and ECS field authorities remain shared.
let c = import "composition.ncl" in
let connection_component = import "catalogue/source-connections.ncl" in
let finding_targets = import "catalogue/finding-body/action-targets.ncl" in
fun body =>
let target = body.fields."entity.target" in
# Keep distinct producer UID and UUID values on the same ECS session entity.
# This deliberately widens only the previous scalar-only ID restriction.
let session_case = target.variant.cases.session in
let alias_session = (std.record.remove "fields" session_case) & {
  fields = (std.record.remove "id" session_case.fields) &
    (if std.record.has_field "raw.uid_alt" session_case.fields then {} else {
      "raw.uid_alt" = finding_targets.fields."entity.target".variant.cases.session.fields."raw.uid_alt",
    }) & {
    id = (std.record.remove "cardinality" session_case.fields.id) & {cardinality = "native"},
  },
} in
let selected_target = (std.record.remove "variant" target) & {
  variant = (std.record.remove "cases" target.variant) & {
    cases = c.fields {
      retained = std.record.remove "session" target.variant.cases,
      session = {session = alias_session},
      connection = {connection = finding_targets.fields."entity.target".variant.cases.connection},
    },
  },
} in
(std.record.remove "record_references" (std.record.remove "fields" body)) & {
  fields = c.fields {
    retained = std.record.remove "entity.target" body.fields,
    owners = {"entity.target" = selected_target},
    connection = connection_component.fields,
  },
  record_references = c.fields {
    retained = body.record_references,
    connection = connection_component.record_references,
  },
}
