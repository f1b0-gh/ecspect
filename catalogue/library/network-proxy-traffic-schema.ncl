let cfg=import "network-proxy-traffic.ncl" in
let previous=import "network-cumulative-traffic-schema.ncl" in
{
 fields={
  "%{cfg.root}"=std.record.get cfg.prior_root previous.fields,
  "%{cfg.owner_reference}"={cardinality="scalar"},
 },
 record_references={proxy_traffic_owner={source=cfg.owner_reference,target=cfg.root}},
}
