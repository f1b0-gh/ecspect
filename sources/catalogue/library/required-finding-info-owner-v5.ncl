# Reuse the declared Entity leaves and their constraints under an explicit owner.
fun definition =>
let previous_schema = definition.schema in
let previous_fields = previous_schema.fields in
# Other dotted declarations remain at their original paths, including the named
# entity.target collection used by native route bindings.
# Existing reference descents from entity name these four relative leaves.
let relocated = [
  "entity.id",
  "entity.name",
  "entity.sub_type",
  "entity.relationships.owns.entity.id",
  "entity.relationships.administers.entity.id",
  "entity.relationships.depends_on.entity.id",
  "entity.relationships.supervises.entity.id",
] in
let is_entity_leaf = fun field => std.array.elem field relocated in
let entity_leaves = std.array.filter is_entity_leaf (std.record.fields previous_fields) in
let relative_fields = std.record.from_array (std.array.map (fun path => {
  field = std.string.substring 7 (std.string.length path) path,
  value = std.record.get path previous_fields,
}) entity_leaves) in
let prior_entity =
  if std.record.has_field "entity" previous_fields
  then previous_fields.entity
  else {cardinality = "scalar", fields = {}}
in
let retained = std.record.filter (fun field _ => field != "entity" && !(is_entity_leaf field)) previous_fields in
let updated_entity = std.record.remove "fields" prior_entity & {
  fields = prior_entity.fields & relative_fields,
} in
(std.record.remove "schema" definition) & {
  schema = (std.record.remove "fields" previous_schema) & {fields = retained & {entity = updated_entity}},
}
