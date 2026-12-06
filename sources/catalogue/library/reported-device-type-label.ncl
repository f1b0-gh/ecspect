# Retain source wording when the native host.type holds the normalized code.
let owner_path = "ecspect.target.host_observation" in
{
  extend_schema = fun schema =>
    let observation = schema.fields."%{owner_path}" in
    let existing = if std.record.has_field "not_together" observation
      then observation.not_together else [] in
    schema & {fields."%{owner_path}" = {
      fields.reported_type_label = {cardinality = "scalar", min_length = 1},
      not_together | force = existing @ [["type_label_ref", "reported_type_label"]],
    }},
  extend_definition = fun definition =>
    definition & {fields | force = definition.fields @ [{
      path = "%{owner_path}.reported_type_label", type = "keyword",
      description = "Verbatim source Device type label when it has no exact host.type reference.",
    }]},
}
