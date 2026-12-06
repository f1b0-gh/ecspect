let cfg = import "../../../library/network-cumulative-traffic.ncl" in
let prior = import "../event_traffic_links/main.ncl" in
(cfg.without ["name","fields"] prior) & {
  name = "event_cumulative_traffic_links",
  fields = [{path=cfg.owner_reference,type="keyword"}],
}
