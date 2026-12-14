(import "../library/network-traffic-rule.ncl") {
  seed = import "network_activity_count.ncl",
  conversion_id = "ocsf.network_activity.traffic",
  profile_id = "profiles/network/network_traffic",
}
