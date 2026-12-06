let cfg = import "../../../library/network-cumulative-traffic.ncl" in
let prior = import "../traffic_observation/main.ncl" in
let references = std.array.map (fun counter => "%{cfg.current_root}.%{counter.source}_ref") cfg.counters in
(cfg.without ["name","instantiated_as","fields"] prior) & {
  name = "cumulative_traffic_observation", instantiated_as = "cumulative_traffic_observation",
  fields = (std.array.map (fun field => (std.record.remove "path" field) & {path=cfg.rebase_path field.path})
    (std.array.filter (fun field => !(std.array.elem field.path references)) prior.fields)) @
    (std.array.map (fun counter => {path="%{cfg.cumulative_root}.%{counter.native}",type="long",ecs_reuse=counter.native}) cfg.counters),
}
