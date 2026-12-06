(import "../library/network-traffic-rule.ncl") {
  seed = import "smb_activity_count.ncl",
  conversion_id = "ocsf.smb_activity.traffic",
  profile_id = "profiles/endpoint/network_traffic",
}
