(import "../library/network-traffic-rule.ncl") {
  seed = import "ssh_activity_count.ncl",
  conversion_id = "ocsf.ssh_activity.traffic",
  profile_id = "profiles/network/network_traffic",
}
