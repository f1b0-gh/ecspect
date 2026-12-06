(import "../library/network-proxy-traffic-rule.ncl") {
 seed=import "network_activity_count.ncl",conversion_id="ocsf.network_activity.proxy_traffic",domain="network",other_traffic=true,
}
