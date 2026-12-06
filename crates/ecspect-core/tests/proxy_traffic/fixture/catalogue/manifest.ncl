let prior = import "../../../cumulative_traffic/fixture/catalogue/manifest.ncl" in
(std.record.remove "entries" prior) & {
 entries=(std.array.map (fun entry => (std.record.remove "module" entry) & {
   module=if entry.kind == "record" then "record.ncl" else entry.module
 }) prior.entries) @ [
  {id="objects/proxy_traffic_observation",kind="extension_object",module="proxy.ncl"},
  {id="objects/proxy_traffic_timespan",kind="extension_object",module="proxy-timespan.ncl"},
  {id="objects/event_proxy_traffic_links",kind="extension_object",module="proxy-links.ncl"},
  {id="objects/related_proxy_event",kind="extension_object",module="related-proxy.ncl"},
 ],
}
