let activity_donor = import "win_registry_value_activity_count.ncl" in
let query_donor = import "win_registry_value_query_count_registry_value_inventory.ncl" in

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
    meaning = "Construct the reported current Registry value. Compose its full ECS path from the reported key path and name, retain the name separately, and keep the original source evidence. An explicitly empty name identifies the unnamed value without appending a synthetic name.",
    records = {
      source_path = ["reg_value"],
      source_object = "win/reg_value",
      target_collection = "registry",
      target_shape = "scalar",
      require_source = true,
      fields = [{source = "name", target = "value"}],
      compose_registry_value_path = true,
      registry_default_value_marker = donor.source.class == "win/registry_value_query",
      linked_records = [],
    },
  },
} in
{
  value_activity = group activity_donor "records/windows_registry_value_activity_source_roots",
  value_query = group query_donor "records/windows_registry_value_query_source_roots",
}
