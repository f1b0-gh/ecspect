(import "../library/network-proxy-traffic-rule.ncl") {
 seed=import "web_resource_access_activity_count.ncl",conversion_id="ocsf.web_resource_access_activity.proxy_traffic",domain="identity",other_traffic=false,
}
