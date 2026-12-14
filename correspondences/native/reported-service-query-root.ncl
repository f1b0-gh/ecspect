let donor = import "service_query_count_service_inventory.ncl" in
{
  format_version = 1,
  id = "ocsf.service_query.reported_service",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/reported_service_query_source_context",
    } else route
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_service",
    meaning = "Construct the reported inventory service from its name or textual UID and retain its version when supplied. This projection does not establish a tracing-service or hosted-service reference.",
    records = {
      source_path = ["service"],
      source_object = "service",
      target_collection = "service",
      target_shape = "scalar",
      require_source = true,
      fields = [
        {source = "name", target = "name"},
        {source = "uid", target = "id"},
        {source = "version", target = "version"},
      ],
      linked_records = [],
    },
  },
}
