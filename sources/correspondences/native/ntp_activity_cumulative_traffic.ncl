(import "../library/network-cumulative-traffic-rule.ncl") {
  seed=import "ntp_activity_count.ncl",
  conversion_id="ocsf.ntp_activity.cumulative_traffic",
  profile_id="profiles/network/network_cumulative_traffic",
}
