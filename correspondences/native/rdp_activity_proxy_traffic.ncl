(import "../library/network-proxy-traffic-rule.ncl") {
 seed=import "rdp_activity_count.ncl",conversion_id="ocsf.rdp_activity.proxy_traffic",domain="network",other_traffic=true,
}
