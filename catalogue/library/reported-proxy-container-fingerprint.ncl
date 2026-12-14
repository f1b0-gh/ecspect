# A Container fingerprint refers to a hash on the same Proxy relay.
let container_root = "ecspect.target.container_observation" in
let role = "source_context" in
let source_route = fun selection => {
  root = container_root,
  descend = [{field = "fingerprint", variant = selection}, {field = "value_ref"}],
} in
{
  schema = fun schema =>
    let rows = std.record.get container_root schema.fields in
    let original = rows.fields.fingerprint in
    let scoped = (std.record.remove "fields" original) & {
      fields = original.fields & {"%{role}" = {cardinality = "scalar"}},
      variant = {field = role, required = false, untagged = {}, cases.proxy = {}},
    } in
    let existing = schema.record_references.container_fingerprint in
    (std.record.remove "fields" (std.record.remove "record_references" schema)) & {
      fields = (std.record.remove container_root schema.fields) & {
        "%{container_root}" = (std.record.remove "fields" rows) & {
          fields = (std.record.remove "fingerprint" rows.fields) & {fingerprint = scoped},
        },
      },
      record_references = (std.record.remove "container_fingerprint" schema.record_references) & {
        container_fingerprint = (std.record.remove "source" existing) & {
          source = source_route {untagged = true},
        },
        proxy_container_fingerprint = {
          source = source_route "proxy",
          target = existing.target & {variant = "proxy_address"},
          within = {kind = "source_ancestor_reference", depth = 0, field = "proxy_ref", target_field = "hash"},
        },
      },
    },
  authority = fun definition =>
    (std.record.remove "fields" definition) & {
      fields = definition.fields @ [{
        path = "%{container_root}.fingerprint.%{role}",
        type = "keyword",
        allowed_values = ["proxy"],
        description = "Identifies a container fingerprint reported by the selected Proxy relay.",
      }],
    },
}
