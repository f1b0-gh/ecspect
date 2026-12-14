let prior = import "../../../cumulative_traffic/fixture/catalogue/cumulative.ncl" in
(std.record.remove "fields" (std.record.remove "instantiated_as" (std.record.remove "name" prior))) & {
  name="proxy_traffic_observation", instantiated_as="proxy_traffic_observation",
  fields=std.array.map (fun f => (std.record.remove "path" f) & {
    path=std.string.replace "cumulative_traffic_observation" "proxy_traffic_observation" f.path
  }) prior.fields,
}
