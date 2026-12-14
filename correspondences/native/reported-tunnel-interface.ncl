# Reuse the Network Interface fields while retaining the distinct Tunnel role.
let donor = import "reported-dhcp-relay.ncl" in
let peer_endpoints = import "tunnel_activity_peer_endpoints.ncl" in
{
  source = peer_endpoints.source,
  routes = peer_endpoints.routes,
  source_owner = {path = ["tunnel_interface"], object = "network_interface"},
  target_owner = {
    reference = "event.ecspect.tunnel.interface_ref",
    native_binding = "tunnel_interface",
    collection = "entity.target",
    variant = "network_interface",
  },
  identity = donor.identity,
  values = donor.values,
  ports = donor.ports,
}
