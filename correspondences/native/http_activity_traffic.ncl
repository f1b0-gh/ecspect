(import "../library/network-traffic-rule.ncl") {
  seed = import "http_activity_count.ncl",
  conversion_id = "ocsf.http_activity.traffic",
  profile_id = "profiles/network/network_traffic",
}
