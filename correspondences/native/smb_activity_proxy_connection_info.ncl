(import "../library/shared-proxy-conversion-routes.ncl") {
  proxy = import "network_activity_proxy_connection_info.ncl",
  traffic = import "smb_activity_proxy_traffic.ncl",
  ordinary = import "smb_activity_connection_info.ncl",
  conversion_id = "ocsf.smb_activity.proxy_connection_info",
}
