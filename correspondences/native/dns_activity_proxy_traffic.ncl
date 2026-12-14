(import "../library/network-proxy-traffic-rule.ncl") {
 seed=import "dns_activity_count.ncl",conversion_id="ocsf.dns_activity.proxy_traffic",domain="network",other_traffic=true,
}
