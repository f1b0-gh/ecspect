fun {seed,conversion_id,profile_id} =>
let identities=std.array.map (fun pair => {
  source_path=[pair.source],source_object="network_endpoint",target_owner=pair.target,
  when_present=["cumulative_traffic"],
  witnesses=[
    {source_field="ip",target_field="ip",comparison="ip",anchor=true},
    {source_field="hostname",target_field="domain",comparison="text",anchor=true},
    {source_field="port",target_field="port",comparison="port",anchor=false},
  ],
  meaning="Bind the independently supplied source and destination of the cumulative flow. Require a matching IP or exact nonblank hostname for each peer and agreement of every supplied witness. No swap, NAT inference, array selection or identity from ports alone.",
}) [{source="src_endpoint",target="source"},{source="dst_endpoint",target="destination"}] in
{
  format_version=seed.format_version,id=conversion_id,source=seed.source,
  routes=std.array.map (fun route => (std.record.remove "target" route) & {
    source_identities=identities,
    target=if route.target.kind == "event" then
      (std.record.remove "profiles" route.target) & {profiles=[profile_id]}
    else {kind="record",definition="records/network_cumulative_traffic_unclassified"},
  }) seed.routes,
  rules=[],
  source_owned_groups=[{
    id="cumulative_traffic",source_field="cumulative_traffic",
    meaning="Preserve cumulative counters since flow start, their explicit owner and reported window, independently of current traffic and proxy traffic. Outbound follows source-to-destination and inbound the reverse after both peer identities are established. Reuse exact ECS leaf types at explicit cumulative placements; preserve current counters. No sum, subtraction, total, timestamp partner, duration conversion, role or identity is inferred. Equal values do not merge observations. Full descriptive timespan consistency is not certified by field conversion.",
    records=import "network-cumulative-traffic-records.ncl",
  }],
}
