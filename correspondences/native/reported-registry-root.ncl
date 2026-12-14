# Preserve the key path literally. Value roots require a separate projection,
# because ECS registry.path includes the value name when one is present.
let activity_donor = import "win_registry_key_activity_count.ncl" in
let query_donor = import "win_registry_key_query_count_registry_key_inventory.ncl" in

let group = fun donor reserved_definition => {
  format_version = 1,
  id = "ocsf.%{donor.source.class}.reported_registry_root",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = reserved_definition,
    } else route
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_registry_root",
    meaning = "Construct the reported current Windows Registry key from its full path. Retain the exact source spelling without splitting the hive or substituting the prior key.",
    records = {
      source_path = ["reg_key"],
      source_object = "win/reg_key",
      target_collection = "registry",
      target_shape = "scalar",
      require_source = true,
      fields = [{source = "path", target = "path"}],
      linked_records = [],
    },
  },
} in
{
  key_activity = group activity_donor "records/windows_registry_key_activity_source_roots",
  key_query = group query_donor "records/windows_registry_key_query_source_roots",
}
