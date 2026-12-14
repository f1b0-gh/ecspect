# Reuse the qualified proxy constructor and the class's installed route identities.
fun {proxy, traffic, ordinary, conversion_id} =>
let fallback = std.array.at 0 (std.array.filter (fun route => route.target.kind == "record") ordinary.routes) in
{
  format_version = proxy.format_version,
  id = conversion_id,
  source = traffic.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "event" then route else
      (std.record.remove "target" route) & {target = fallback.target}) traffic.routes,
  rules = proxy.rules,
  connection_records = proxy.connection_records,
}
