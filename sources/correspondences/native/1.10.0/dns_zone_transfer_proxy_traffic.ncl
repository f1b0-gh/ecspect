(import "upgrade-owned.ncl") ((import "../../library/network-proxy-traffic-rule.ncl") {
  seed = import "dns_zone_transfer_zone_name.ncl",
  conversion_id = "ocsf.dns_zone_transfer_activity.proxy_traffic",
  domain = "network", other_traffic = true,
})
