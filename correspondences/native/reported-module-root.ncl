let activity_donor = import "module_activity_count.ncl" in
let query_donor = import "module_query_count_module_inventory.ncl" in
let group = fun donor reserved_definition => {
  format_version = 1,
  id = "ocsf.%{donor.source.class}.reported_module",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = reserved_definition,
    } else route
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_module",
    meaning = "Construct the reported module from its source function name or loading type. Preserve reported address spellings and reserved type codes. File and invocation records require their own occurrence evidence.",
    records = {
      source_path = ["module"],
      source_object = "module",
      target_collection = "ecspect.target.module",
      target_shape = "scalar",
      require_source = true,
      fields = [
        {source = "function_name", target = "function_name"},
        {source = "base_address", target = "base_address"},
        {source = "start_address", target = "start_address"},
      ],
      enumerations = [{
        source = "load_type_id",
        source_label = "load_type",
        target = "load_type",
        target_label = "load_type_label",
        target_unmapped = "unmapped_load_type_code",
        known_values = [
          {source_id = 1, target_value = "standard"},
          {source_id = 2, target_value = "non_standard"},
          {source_id = 3, target_value = "shellcode"},
          {source_id = 4, target_value = "mapped"},
          {source_id = 5, target_value = "nonstandard_backed"},
        ],
      }],
      linked_records = [],
    },
  },
} in
{
  activity = group activity_donor "records/unclassified",
  query = group query_donor "records/module_query_source_roots",
}
