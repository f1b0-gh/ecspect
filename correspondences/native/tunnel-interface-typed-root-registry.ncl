let interface = import "reported-tunnel-interface.ncl" in
let tunnel_context = {
  path = "ecspect.target.event.network_context",
  predicate = "text_equals",
  value = "tunnel",
} in
let guarded = fun route =>
  let inherited_guards = if std.record.has_field "context" route then route.context else [] in
  let selection = if std.record.has_field "context" route then std.record.remove "context" route else route in
  selection & {context = inherited_guards @ [tunnel_context]}
in
{
  format_version = 1,
  id = "ocsf.tunnel_activity.reported_interface",
  source = interface.source,
  routes = std.array.map guarded interface.routes,
  rules = [],
  fresh_records = {
    id = "reported_tunnel_interface",
    meaning = "Construct one virtual tunnel interface with its own address occurrences in an independently identified Tunnel context.",
    records.reported_tunnel_interface = std.record.remove "source" (std.record.remove "routes" interface),
  },
}
