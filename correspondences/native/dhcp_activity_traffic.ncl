(import "../library/network-traffic-rule.ncl") {
  seed = import "dhcp_activity_count.ncl",
  conversion_id = "ocsf.dhcp_activity.traffic",
  profile_id = "profiles/network/network_traffic",
}
