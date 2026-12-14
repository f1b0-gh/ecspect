# Keep Container tag references separate from Image tags on the same labels dictionary.
let observation = "ecspect.target.container_observation" in
let tag_field = "proxy_tags" in
let source_route = fun member => {root = observation, descend = [{field = tag_field}, {field = member}]} in
let target_route = fun selection => {
  root = "container", descend = [{field = "labels"}], dictionary = selection, value_type = "string",
} in
let entry = {kind = "source_entry_reference", depth = 1, field = "key_ref"} in
{
  schema = fun tag_rules => fun schema =>
    let rows = std.record.get observation schema.fields in
    (std.record.remove "fields" (std.record.remove "record_references" schema)) & {
      fields = (std.record.remove observation schema.fields) & {
        "%{observation}" = (std.record.remove "fields" rows) & {
          fields = rows.fields & {"%{tag_field}" = tag_rules},
        },
      },
      record_references = schema.record_references & {
        proxy_container_tag_key = {
          source = source_route "key_ref",
          target = target_route "keys",
          within = {kind = "source_reference", field = "native_ref"},
        },
        proxy_container_tag_value = {
          source = source_route "value_ref", target = target_route "values", within = entry,
        },
        proxy_container_tag_values = {
          source = source_route "values_refs", target = target_route "values", within = entry,
        },
      },
    },
  authority = {
    name = "proxy_container_tags",
    instantiated_as = tag_field,
    roles = ["target"],
    state_graph = false,
    within = ["container_observation"],
    fields = std.array.map (fun member => {
      path = "%{observation}.%{tag_field}.%{member}", type = "keyword",
    }) ["key_ref", "value_ref", "values_refs"],
  },
}
