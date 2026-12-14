(import "../library/network-proxy-traffic-rule.ncl") {
 seed=import "smb_activity_count.ncl",conversion_id="ocsf.smb_activity.proxy_traffic",domain="endpoint",other_traffic=true,
}
