let cfg=import "../../catalogue/library/network-proxy-traffic.ncl" in
let prior=import "network-cumulative-traffic-records.ncl" in
(cfg.without ["id","target_collection","event_reference","event_binding","children"] prior) & {
 id="proxy_traffic_observation",target_collection=cfg.root,event_reference=cfg.owner_reference,event_binding="proxy_traffic_owner",
 children=std.array.map (fun child => (std.record.remove "enumerations" child) & {
  enumerations=std.array.map (fun rule =>
   (cfg.without ["target_path","target_label_path","target_unmapped_path","target_object"] rule) & {
    target_path=cfg.rebase_path rule.target_path,
    target_label_path=cfg.rebase_path rule.target_label_path,
    target_unmapped_path=cfg.rebase_path rule.target_unmapped_path,
    target_object="objects/extensions/proxy_traffic_timespan",
   }
  ) child.enumerations,
 }) prior.children,
}
