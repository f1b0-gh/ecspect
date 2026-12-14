let cfg = import "../../catalogue/library/network-cumulative-traffic.ncl" in
let prior = import "network-traffic-records.ncl" in
(cfg.without ["id","target_collection","event_reference","event_binding","fields","children"] prior) & {
  id="cumulative_traffic_observation",target_collection=cfg.cumulative_root,
  event_reference=cfg.owner_reference,event_binding="cumulative_traffic_owner",
  fields=std.array.map (fun field =>
    if std.record.has_field "carrier" field then
      (cfg.without ["target","carrier","binding","carrier_shape"] field) & {target=field.carrier}
    else field
  ) prior.fields,
  children=std.array.map (fun child =>
    if child.source_object == "timespan" then
      (std.record.remove "enumerations" child) & {
        enumerations=std.array.map (fun rule =>
          (cfg.without ["target_path","target_label_path","target_unmapped_path","target_object"] rule) & {
            target_path=cfg.rebase_path rule.target_path,
            target_label_path=cfg.rebase_path rule.target_label_path,
            target_unmapped_path=cfg.rebase_path rule.target_unmapped_path,
            target_object="objects/extensions/cumulative_traffic_timespan",
          }
        ) child.enumerations,
      }
    else child
  ) prior.children,
}
