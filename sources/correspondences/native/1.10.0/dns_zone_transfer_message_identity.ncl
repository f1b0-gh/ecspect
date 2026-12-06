let base = (import "dns-zone-route.ncl") "message_identity" ["profiles/network/ai_message_context", "profiles/network/event_result"]
  (import "dns_activity_message_uid_pair.ncl").rules in
let typed_routes = std.array.map (fun route =>
  if route.target.kind == "record" then
    std.record.remove "target" route & {target = {kind = "record", definition = "records/unclassified_message_context"}}
  else route
) base.routes in
std.record.remove "routes" base & {routes = typed_routes}
