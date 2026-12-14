(import "upgrade-owned.ncl") (
(import "../../library/network-traffic-rule.ncl") {
  seed = import "dns_zone_transfer_zone_name.ncl",
  conversion_id = "ocsf.dns_zone_transfer_activity.traffic",
  profile_id = "profiles/network/network_traffic",
}
)
