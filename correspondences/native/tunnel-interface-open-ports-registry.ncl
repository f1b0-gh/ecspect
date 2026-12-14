let interface = import "reported-tunnel-interface-open-ports.ncl" in
{
  format_version = 1,
  id = "ocsf.tunnel_activity.reported_interface_open_ports",
  source = interface.source,
  routes = interface.routes,
  rules = [],
  fresh_records = {
    id = "reported_tunnel_interface_ports",
    meaning = "Attach reported open-port occurrences only to the independently identified Tunnel interface, with exact protocol values and source pointers.",
    records.reported_tunnel_interface_ports = {
      source_owner = interface.source_owner,
      target_owner = interface.target_owner,
      collection = interface.collection,
    },
  },
}
