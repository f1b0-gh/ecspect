# Registry candidate for the proxy-to-remote connection in Network Activity.
let seed = import "network_activity_count.ncl" in
let base = import "../library/network-connection-records.ncl" in
let layout = import "../../catalogue/library/proxy-reference-candidate.ncl" in
let excluded = ["source_path", "target_collection", "network_path", "bindings"] in
let shared = std.array.fold_left (fun acc key => std.record.remove key acc) base excluded in
{
  format_version = seed.format_version,
  id = "ocsf.network_activity.proxy_connection_info",
  source = seed.source,
  routes = std.array.map (fun route => (std.record.remove "target" route) & {
    target = if route.target.kind == "event" then
      (std.record.remove "profiles" route.target) & {profiles = ["profiles/network/network_proxy_traffic"]}
    else {kind = "record", definition = "records/connection_unclassified"},
  }) seed.routes,
  rules = [],
  connection_records = {
    id = "proxy_connection_info",
    meaning = "Preserve the proxy-to-remote connection and its session independently of the principal connection and proxy traffic. Keep the source distinctions for direction, enums, exact integers and optional facts. Link the reported proxy server only through an admitted original occurrence.",
    records = shared & {
      source_path = ["proxy_connection_info"],
      target_collection = layout.observation,
      network_path = layout.carrier,
      bindings = std.record.map (fun _ id => std.string.replace "finding_connection_" "proxy_connection_" id) base.bindings
        & {proxy_ref = "proxy_connection_server"},
    },
  },
}
