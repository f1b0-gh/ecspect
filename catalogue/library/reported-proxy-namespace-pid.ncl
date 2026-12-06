# The reported namespace PID must resolve within the exact witnessed process.
let proxy = "ecspect.proxy" in
let owner = "%{proxy}.namespace_process_ref" in
let value = "%{proxy}.namespace_pid_ref" in
let scalar = {cardinality = "scalar"} in
let relay = {root = "related", variant = "proxy_address"} in
let source_route = fun field_path => relay & {descend = [{field = field_path}]} in
let pair = {
  "%{owner}" = [[value]],
  "%{value}" = [[owner]],
} in
let describe = {
  "%{owner}" = "Pointer to the original process associated with this Proxy namespace PID.",
  "%{value}" = "Pointer to the original ECS vpid field on the witnessed Proxy process.",
} in
{
  schema = fun pid_binding => fun schema =>
    let original_related = schema.fields.related in
    let retained = if std.record.has_field "dependent_any_of" original_related
      then original_related.dependent_any_of else {} in
    let plain = original_related.variant.untagged in
    (std.record.remove "fields" (std.record.remove "record_references" schema)) & {
      fields = (std.record.remove "related" schema.fields) & {
        related = (std.record.remove "fields"
          (std.record.remove "variant"
          (if std.record.has_field "dependent_any_of" original_related
            then std.record.remove "dependent_any_of" original_related else original_related))) & {
          fields = original_related.fields & {"%{owner}" = scalar, "%{value}" = scalar},
          dependent_any_of = retained & pair,
          variant = (std.record.remove "untagged" original_related.variant) & {
            untagged = (std.record.remove "forbidden" plain) & {
              forbidden = plain.forbidden @ [owner, value],
            },
          },
        },
      },
      record_references = schema.record_references & {
        proxy_namespace_process = {
          source = source_route owner,
          target = {root = "process", alternatives = [{root = "process", descend = [{field = "parent"}]}]},
        },
        proxy_namespace_pid = (std.record.remove "source" (std.record.remove "within" pid_binding)) & {
          source = source_route value,
          within = (std.record.remove "field" pid_binding.within) & {field = owner},
        },
      },
    },
  authority = fun definition =>
    (std.record.remove "fields" definition) & {
      fields = definition.fields @ std.array.map (fun field_path => {
        path = "related.%{field_path}", type = "keyword", description = std.record.get field_path describe,
      }) [owner, value],
    },
}
