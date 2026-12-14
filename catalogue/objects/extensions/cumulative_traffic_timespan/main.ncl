let cfg = import "../../../library/network-cumulative-traffic.ncl" in
let prior = import "../traffic_timespan/main.ncl" in
(cfg.without ["name","within","fields"] prior) & {
  name = "cumulative_traffic_timespan", within = ["cumulative_traffic_observation"],
  fields = std.array.map (fun field => (std.record.remove "path" field) & {path=cfg.rebase_path field.path}) prior.fields,
}
