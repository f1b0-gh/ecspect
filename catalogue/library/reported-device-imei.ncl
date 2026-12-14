# An OCSF Device can report both a producer UID and a scalar IMEI.
# Retain the IMEI on the same observation when host.id has a different role.
let owner = "ecspect.target.host_observation" in
let field = {path = "%{owner}.imei", type = "keyword"} in
{
  extend_schema = fun schema =>
    let observation = schema.fields."%{owner}" in
    let existing = if std.record.has_field "not_together" observation
      then observation.not_together else [] in
    schema & {fields."%{owner}" = {
      fields.imei = {cardinality = "scalar"},
      not_together | force = existing @ [["imei", "imei_ref"]],
    }},
  extend_definition = fun definition =>
    definition & {fields | force = definition.fields @ [field]},
}
