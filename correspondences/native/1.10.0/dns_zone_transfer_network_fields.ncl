let build = import "dns-zone-route.ncl" in
let base = build "network_fields" [
  "profiles/network/network_application", "profiles/network/network_protocol",
  "profiles/network/network_observation",
] (
  (import "dns_activity_network_application.ncl").rules
  @ (import "dns_activity_network_protocol.ncl").rules
  @ (import "dns_activity_observation_point.ncl").rules
) in
base & {peer_records = (import "dns_activity_observation_point.ncl").peer_records}
