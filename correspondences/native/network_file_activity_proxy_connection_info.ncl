(import "../library/shared-proxy-conversion-routes.ncl") {
  proxy = import "network_activity_proxy_connection_info.ncl",
  traffic = import "network_file_activity_proxy_traffic.ncl",
  ordinary = import "network_file_activity_connection_info.ncl",
  conversion_id = "ocsf.network_file_activity.proxy_connection_info",
}
