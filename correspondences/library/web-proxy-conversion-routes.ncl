# Web-resource events have a proxy leg without an ordinary connection route.
fun {proxy, traffic, conversion_id} =>
{
  format_version = proxy.format_version,
  id = conversion_id,
  source = traffic.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "event" then route else
      (std.record.remove "target" route) & {target = {kind = "record", definition = "records/connection_unclassified"}}) traffic.routes,
  rules = proxy.rules,
  connection_records = proxy.connection_records,
}
