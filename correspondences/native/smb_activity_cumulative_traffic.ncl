(import "../library/network-cumulative-traffic-rule.ncl") {
  seed=import "smb_activity_count.ncl",
  conversion_id="ocsf.smb_activity.cumulative_traffic",
  profile_id="profiles/endpoint/network_cumulative_traffic",
}
