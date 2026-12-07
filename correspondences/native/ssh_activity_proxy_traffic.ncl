(import "../library/network-proxy-traffic-rule.ncl") {
 seed=import "ssh_activity_count.ncl",conversion_id="ocsf.ssh_activity.proxy_traffic",domain="network",other_traffic=true,
}
