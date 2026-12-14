# Both OCSF classes report one User about which the observation was made.
let inventory = import "user_inventory_status_user_inventory.ncl" in
let query = import "user_query_status_user_query_inventory.ncl" in
let routes = fun seed => fun fallback => {
  format_version = seed.format_version,
  id = "ocsf.%{seed.source.class}.required_inventory_user",
  source = seed.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then
      (std.record.remove "target" route)
      & {target = {kind = "record", definition = fallback}}
    else route
  ) seed.routes,
} in
[
  routes inventory "records/user_inventory_source_roots",
  routes query "records/user_query_source_roots",
]
