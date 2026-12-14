(import "../library/network-proxy-traffic-rule.ncl") {
 seed=import "dhcp_activity_count.ncl",conversion_id="ocsf.dhcp_activity.proxy_traffic",domain="network",other_traffic=true,
}
