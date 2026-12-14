# Keep the three reported values on the exact related relay.
let leaves = {
  network_zone = "Network zone or LAN segment reported for this proxy relay.",
  virtual_subnet_id = "Virtual subnet identifier reported for this proxy relay.",
  virtual_private_cloud_id = "Virtual private cloud identifier reported for this proxy relay.",
} in
let prefix = "ecspect.proxy" in
let leaf_names = std.record.fields leaves in
let paths = std.array.map (fun field => "%{prefix}.%{field}") leaf_names in
let additions = std.array.fold_left (fun collected path =>
  collected & {"%{path}" = {cardinality = "scalar", min_length = 1}}) {} paths in
{
  schema = fun schema =>
    let previous = schema.fields.related in
    let original = previous.variant.untagged in
    (std.record.remove "fields" schema) & {
      fields = (std.record.remove "related" schema.fields) & {
        related = (std.record.remove "fields" (std.record.remove "variant" previous)) & {
          fields = previous.fields & additions,
          variant = (std.record.remove "untagged" previous.variant) & {
            untagged = (std.record.remove "forbidden" original) & {
              forbidden = original.forbidden @ paths,
            },
          },
        },
      },
    },
  authority = fun host => fun definition =>
    let scope = "ecspect.target.host_observation" in
    let types = std.array.fold_left (fun acc field => acc & {"%{field.path}" = field.type})
      {} (std.array.filter (fun field =>
        std.array.elem field.path (std.array.map (fun leaf => "%{scope}.%{leaf}") leaf_names))
      host.fields) in
    (std.record.remove "fields" definition) & {
      fields = definition.fields @ std.array.map (fun leaf => {
        path = "related.%{prefix}.%{leaf}",
        type = std.record.get "%{scope}.%{leaf}" types,
        description = std.record.get leaf leaves,
      }) leaf_names,
    },
}
