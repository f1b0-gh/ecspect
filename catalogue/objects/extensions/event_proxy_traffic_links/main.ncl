let cfg=import "../../../library/network-proxy-traffic.ncl" in
let prior=import "../event_cumulative_traffic_links/main.ncl" in
(cfg.without ["name","fields"] prior) & {
 name="event_proxy_traffic_links",
 fields=[{path=cfg.owner_reference,type="keyword",description=cfg.meaning}],
}
