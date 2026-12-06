(import "../library/network-cumulative-traffic-rule.ncl") {
  seed=import "dns_activity_count.ncl",
  conversion_id="ocsf.dns_activity.cumulative_traffic",
  profile_id="profiles/network/network_cumulative_traffic",
}
