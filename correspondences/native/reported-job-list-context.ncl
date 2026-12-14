# A reserved activity may still have an independently identified primary Job.
fun declaration =>
let qualified_routes = std.array.map (fun route =>
  if route.target.definition == "records/unclassified"
  then route & {context = [
    {predicate = "text_equals", path = "event.ecspect.job.primary_role", value = "job"},
  ]}
  else route
) declaration.routes in
std.record.remove "routes" declaration & {routes = qualified_routes}
