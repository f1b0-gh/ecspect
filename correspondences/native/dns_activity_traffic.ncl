(import "../library/network-traffic-rule.ncl") {
  seed = import "dns_activity_count.ncl",
  conversion_id = "ocsf.dns_activity.traffic",
  profile_id = "profiles/network/network_traffic",
}
