(import "../library/shared-proxy-conversion-routes.ncl") {
  proxy = import "network_activity_proxy_connection_info.ncl",
  traffic = import "ftp_activity_proxy_traffic.ncl",
  ordinary = import "ftp_activity_connection_info.ncl",
  conversion_id = "ocsf.ftp_activity.proxy_connection_info",
}
