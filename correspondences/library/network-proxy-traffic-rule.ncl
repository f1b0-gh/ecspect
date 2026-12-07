fun {seed,conversion_id,domain,other_traffic} =>
let cfg=import "../../catalogue/library/network-proxy-traffic.ncl" in
{
 format_version=seed.format_version,id=conversion_id,source=seed.source,
 routes=std.array.map (fun route => (std.record.remove "target" route) & {
  target=if route.target.kind=="event" then (std.record.remove "profiles" route.target) & {
   profiles=(if other_traffic then ["profiles/%{domain}/network_cumulative_traffic"] else []) @ ["profiles/%{domain}/network_proxy_traffic"],
  } else {kind="record",definition=if other_traffic then "records/network_all_traffic_unclassified" else "records/network_proxy_traffic_unclassified"},
 }) seed.routes,
 rules=[],
 source_owned_groups=[{id="proxy_traffic",source_field="proxy_traffic",meaning=cfg.meaning,records=import "network-proxy-traffic-records.ncl"}],
}
