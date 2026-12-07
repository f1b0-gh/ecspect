# Keep the normal SSH route witnesses and use an explicit record for reserved activities.
let declaration = import "ssh_activity_reported_hassh.ncl" in
let rewrite_reserved = fun route =>
  if route.target.kind == "record" then
    (std.record.remove "target" route) & {
      target = {kind = "record", definition = "records/ssh_hassh_source"},
    }
  else route in
(std.record.remove "routes" declaration) & {
  routes = std.array.map rewrite_reserved declaration.routes,
}
