(import "../library/web-proxy-conversion-routes.ncl") {
  proxy = import "network_activity_proxy_connection_info.ncl",
  traffic = import "web_resource_access_activity_proxy_traffic.ncl",
  conversion_id = "ocsf.web_resource_access_activity.proxy_connection_info",
}
