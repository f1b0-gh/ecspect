(import "../library/network-proxy-traffic-rule.ncl") {
 seed=import "ftp_activity_count.ncl",conversion_id="ocsf.ftp_activity.proxy_traffic",domain="data",other_traffic=true,
}
