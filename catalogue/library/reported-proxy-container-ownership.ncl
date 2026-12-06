# A relay and its reported container observation refer to each other.
let relay_root = "related" in
let container_root = "ecspect.target.container_observation" in
let link = "ecspect.proxy.container_ref" in
let backlink = "proxy_ref" in
let scalar = {cardinality = "scalar"} in
let relay = {root = relay_root, variant = "proxy_address"} in
let container_row = {root = container_root} in
let add_field = fun owner => fun name =>
  (std.record.remove "fields" owner) & {fields = owner.fields & {"%{name}" = scalar}} in
let forbid = fun rule =>
  if std.record.has_field "forbidden" rule then
    (std.record.remove "forbidden" rule) & {forbidden = rule.forbidden @ [link]}
  else rule & {forbidden = [link]} in
let keep_on_relay = fun selector =>
  let denied = std.record.map (fun tag rule => if tag == "proxy_address" then rule else forbid rule)
    selector.cases in
  (std.record.remove "cases" (std.record.remove "untagged" selector)) & {
    cases = denied,
    untagged = forbid selector.untagged,
  } in
let append_authority = fun field_path => fun meaning => fun definition =>
  (std.record.remove "fields" definition) & {
    fields = definition.fields @ [{path = field_path, type = "keyword", description = meaning}],
  } in
{
  schema = fun schema =>
    let relays = std.record.get relay_root schema.fields in
    let containers = std.record.get container_root schema.fields in
    (std.record.remove "fields" (std.record.remove "record_references" schema)) & {
      fields = (std.record.remove relay_root (std.record.remove container_root schema.fields)) & {
        "%{relay_root}" = add_field ((std.record.remove "variant" relays) & {
          variant = keep_on_relay relays.variant,
        }) link,
        "%{container_root}" = add_field containers backlink,
      },
      record_references = schema.record_references & {
        proxy_reported_container = {
          source = relay & {descend = [{field = link}]},
          target = container_row,
          within = {kind = "target_reference", field = backlink},
        },
        container_reported_proxy = {
          source = container_row & {descend = [{field = backlink}]},
          target = relay,
          within = {kind = "target_reference", field = link},
        },
      },
    },
  related_authority = append_authority "%{relay_root}.%{link}"
    "Pointer to the container observation reported by this Proxy relay.",
  container_authority = append_authority "%{container_root}.%{backlink}"
    "Pointer to the exact Proxy relay reporting this container observation.",
}
