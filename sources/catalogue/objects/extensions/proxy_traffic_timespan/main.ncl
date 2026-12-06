let cfg=import "../../../library/network-proxy-traffic.ncl" in
let prior=import "../cumulative_traffic_timespan/main.ncl" in
(cfg.without ["name","within","fields"] prior) & {
 name="proxy_traffic_timespan", within=["proxy_traffic_observation"],
 fields=std.array.map (fun field => (cfg.without ["path","description"] field) & {
  path=cfg.rebase_path field.path,
  description=std.record.get (cfg.rebase_path field.path) cfg.descriptions,
 }) prior.fields,
}
