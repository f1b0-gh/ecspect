(import "../library/network-proxy-traffic-rule.ncl") {
 seed=import "http_activity_count.ncl",conversion_id="ocsf.http_activity.proxy_traffic",domain="network",other_traffic=true,
}
