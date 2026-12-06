(import "../library/network-cumulative-traffic-rule.ncl") {
  seed=import "network_file_activity_count.ncl",
  conversion_id="ocsf.network_file_activity.cumulative_traffic",
  profile_id="profiles/data/network_cumulative_traffic",
}
