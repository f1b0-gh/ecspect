(import "../library/network-traffic-rule.ncl") {
  seed = import "network_file_activity_count.ncl",
  conversion_id = "ocsf.network_file_activity.traffic",
  profile_id = "profiles/data/network_traffic",
}
