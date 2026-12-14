(import "../library/network-traffic-rule.ncl") {
  seed = import "ftp_activity_count.ncl",
  conversion_id = "ocsf.ftp_activity.traffic",
  profile_id = "profiles/data/network_traffic",
}
