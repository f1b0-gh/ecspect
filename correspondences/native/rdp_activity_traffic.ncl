(import "../library/network-traffic-rule.ncl") {
  seed = import "rdp_activity_count.ncl",
  conversion_id = "ocsf.rdp_activity.traffic",
  profile_id = "profiles/network/network_traffic",
}
