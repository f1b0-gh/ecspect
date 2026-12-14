# The relay owns its fingerprint observations and their exact hash occurrences.
let fingerprint = "ecspect.target.endpoint_fingerprint" in
let scope = "source_context" in
let parent = "proxy_ref" in
let relay = {root = "related", variant = "proxy_address"} in
let reported = {root = fingerprint, variant = "proxy"} in
let scalar = {cardinality = "scalar"} in
let list = "ecspect.proxy.fingerprint_refs" in
let relay_links = relay & {descend = [{field = list}]} in
let hash_leaf = {root = "related", descend = [{field = "hash"}], value_type = "string"} in
{
  schema = fun schema =>
    let rows = std.record.get fingerprint schema.fields in
    let relays = schema.fields.related in
    let previous_links = schema.record_references in
    let endpoint_links = previous_links.endpoint_fingerprint_refs in
    let address_layouts = std.array.map (fun refinement =>
      if refinement.field == "ecspect.proxy.layout" then
        let endpoint = refinement.cases.native_endpoint in
        (std.record.remove "cases" refinement) & {
          cases = (std.record.remove "native_endpoint" refinement.cases) & {
            native_endpoint = (std.record.remove "forbidden" endpoint) & {
              forbidden = std.array.filter (fun field => field != list) endpoint.forbidden,
            },
          },
        }
      else refinement) relays.value_variants in
    (std.record.remove "fields" (std.record.remove "record_references" schema)) & {
      fields = (std.record.remove "related" (std.record.remove fingerprint schema.fields)) & {
        related = (std.record.remove "value_variants" relays) & {value_variants = address_layouts},
        "%{fingerprint}" = (std.record.remove "fields" rows) & {
          fields = rows.fields & {"%{scope}" = scalar, "%{parent}" = scalar},
          variant = {field = scope, required = false,
            untagged = {forbidden = [parent]},
            cases.proxy.fields."%{parent}" = scalar & {required = true},
          },
        },
      },
      record_references = (std.record.remove "proxy_fingerprint_refs"
        (std.record.remove "endpoint_fingerprint_refs" previous_links)) & {
        endpoint_fingerprint_refs = (std.record.remove "target" endpoint_links) & {
          target = endpoint_links.target & {variant = {untagged = true}},
        },
        proxy_fingerprint_refs = {
          source = relay_links,
          target = reported,
          within = {kind = "target_reference", field = parent},
        },
        proxy_fingerprint_owner = {
          source = reported & {descend = [{field = parent}]},
          target = relay,
        },
        proxy_fingerprint_value = {
          source = reported & {descend = [{field = "value_ref"}]},
          target = hash_leaf,
          within = {kind = "source_ancestor_reference", depth = 0, field = parent, target_field = "hash"},
        },
      },
    },
  authority = fun definition =>
    (std.record.remove "fields" definition) & {
      fields = definition.fields @ [
        {path = "%{fingerprint}.%{scope}", type = "keyword", allowed_values = ["proxy"],
          description = "Identifies an endpoint fingerprint reported for a proxy relay."},
        {path = "%{fingerprint}.%{parent}", type = "keyword",
          description = "Pointer to the exact proxy relay reporting this fingerprint."},
      ],
    },
}
