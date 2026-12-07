(import "../library/network-proxy-traffic-rule.ncl") {
 seed=import "tunnel_activity_count.ncl",conversion_id="ocsf.tunnel_activity.proxy_traffic",domain="network",other_traffic=true,
}
