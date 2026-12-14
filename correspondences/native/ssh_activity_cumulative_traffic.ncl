(import "../library/network-cumulative-traffic-rule.ncl") {
  seed=import "ssh_activity_count.ncl",
  conversion_id="ocsf.ssh_activity.cumulative_traffic",
  profile_id="profiles/network/network_cumulative_traffic",
}
