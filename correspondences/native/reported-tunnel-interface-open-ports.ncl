# Select only the interface already associated with this Tunnel occurrence.
let donor = import "tunnel_activity_peer_endpoints.ncl" in
let ports = import "reported-interface-open-ports.ncl" in
{
  source = donor.source,
  routes = donor.routes,
  source_owner = {
    path = ["tunnel_interface"],
    object = "network_interface",
  },
  target_owner = {
    inline = "event.ecspect.tunnel.interface",
    via_reference = {
      binding = "tunnel_interface",
      path = "event.ecspect.tunnel.interface_ref",
      collection = "entity.target",
      variant = "network_interface",
      descend = ["ecspect.network_interface"],
    },
  },
  collection = {
    source = ports.source,
    source_object = ports.source_object,
    fields = ports.observed,
  },
}
