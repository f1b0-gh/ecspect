let cfg = import "network-cumulative-traffic.ncl" in
let ordinary_component = import "network-traffic-schema.ncl" in
let prior = std.record.get cfg.current_root ordinary_component.fields in
let references = std.array.map (fun counter => "%{counter.source}_ref") cfg.counters in
let numeric = {cardinality="scalar",minimum=0} in
let counts = {cardinality="scalar",fields={bytes=numeric,packets=numeric}} in
{
  fields = {
    "%{cfg.cumulative_root}" = (std.record.remove "fields" prior) & {
      fields = (cfg.without references prior.fields) & {network=counts,source=counts,destination=counts},
    },
    "%{cfg.owner_reference}" = {cardinality="scalar"},
  },
  record_references = {cumulative_traffic_owner={source=cfg.owner_reference,target=cfg.cumulative_root}},
}
