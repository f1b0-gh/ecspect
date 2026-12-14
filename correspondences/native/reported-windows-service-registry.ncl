let owner = import "reported-windows-service-owner.ncl" in
let reserved = fun route =>
  if route.target.kind == "record" then route & {
    target.definition | force = "records/windows_service_unclassified",
  } else route
in
{
  format_version = 1,
  id = "ocsf.win/windows_service_activity.reported_service_names",
  source = owner.source,
  routes = std.array.map reserved owner.routes,
  rules = [],
  fresh_records = {
    id = "reported_windows_service_names",
    meaning = "Verify source-reported service names against distinct native Windows service observations and retain the original name and role witnesses.",
    records.reported_windows_service_names =
      std.record.remove "source" (std.record.remove "routes" owner),
  },
}
