let relay = import "reported-dhcp-relay.ncl" in
{
  format_version = 1,
  id = "ocsf.dhcp_activity.reported_relay",
  source = relay.source,
  routes = relay.routes,
  rules = [],
  fresh_records = {
    id = "reported_dhcp_relay",
    meaning = "Construct one independently reported DHCP relay with typed interface fields and references to its own address occurrences.",
    records.reported_dhcp_relay = std.record.remove "source" (std.record.remove "routes" relay),
  },
}
