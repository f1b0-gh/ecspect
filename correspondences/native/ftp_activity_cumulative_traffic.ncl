(import "../library/network-cumulative-traffic-rule.ncl") {
  seed=import "ftp_activity_count.ncl",
  conversion_id="ocsf.ftp_activity.cumulative_traffic",
  profile_id="profiles/data/network_cumulative_traffic",
}
