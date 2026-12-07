(import "../../library/shared-proxy-conversion-routes.ncl") {
  proxy = import "network_activity_proxy_connection_info.ncl",
  traffic = import "dns_zone_transfer_proxy_traffic.ncl",
  ordinary = import "dns_zone_transfer_connection_info.ncl",
  conversion_id = "ocsf.dns_zone_transfer_activity.proxy_connection_info",
}
