(import "../library/network-proxy-traffic-rule.ncl") {
 seed=import "ntp_activity_count.ncl",conversion_id="ocsf.ntp_activity.proxy_traffic",domain="network",other_traffic=true,
}
