(import "../library/network-cumulative-traffic-rule.ncl") {
  seed=import "http_activity_count.ncl",
  conversion_id="ocsf.http_activity.cumulative_traffic",
  profile_id="profiles/network/network_cumulative_traffic",
}
