let activity_donor = import "kernel_activity_count.ncl" in
let query_donor = import "kernel_object_query_count_kernel_inventory.ncl" in
let known_types = import "../../catalogue/library/reported-kernel-types.ncl" in
let group = fun donor reserved_definition => {
  format_version = 1,
  id = "ocsf.%{donor.source.class}.reported_kernel",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = reserved_definition,
    } else route
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_kernel",
    meaning = "Construct the reported kernel object with its exact name and type. Keep reserved types and their labels without asserting that a system call was invoked.",
    records = {
      source_path = ["kernel"],
      source_object = "kernel",
      target_collection = "ecspect.target.kernel",
      target_shape = "scalar",
      require_source = true,
      fields = [{source = "name", target = "name"}],
      enumerations = [{
        source = "type_id",
        source_label = "type",
        target = "kind",
        target_label = "type_label",
        target_unmapped = "unmapped_type_code",
        known_values = known_types,
        require_other_label = true,
      }],
      linked_records = [],
    },
  },
} in
{
  activity = group activity_donor "records/reported_kernel_activity_source_context",
  query = group query_donor "records/kernel_object_query_source_roots",
}
