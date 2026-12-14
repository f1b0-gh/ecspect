fun {seed, conversion_id, profile_id} =>
let identities = std.array.map (fun pair => {
  source_path = [pair.source], source_object = "network_endpoint",
  target_owner = pair.target, when_present = ["traffic"],
  witnesses = [
    {source_field="ip", target_field="ip", comparison="ip", anchor=true},
    {source_field="hostname", target_field="domain", comparison="text", anchor=true},
    {source_field="port", target_field="port", comparison="port", anchor=false},
  ],
  meaning = "Bind both independently supplied singleton peers before reusing their ECS counters. At least one matching IP or exact nonblank hostname is required for each peer; every supplied witness must agree. No swap, NAT inference or array occurrence selection. Ports alone do not prove identity.",
}) [{source="src_endpoint",target="source"},{source="dst_endpoint",target="destination"}] in
{
  format_version = seed.format_version, id = conversion_id,
  source = seed.source,
  routes = std.array.map (fun route => (std.record.remove "target" route) & {
    source_identities = identities,
    target = if route.target.kind == "event" then
      (std.record.remove "profiles" route.target) & {profiles=[profile_id]}
    else {kind="record",definition="records/network_traffic_unclassified"},
  }) seed.routes,
  rules = [],
  source_owned_groups = [{
    id = "traffic", source_field = "traffic",
    meaning = "Preserve the reported traffic observation and its window. Outbound counts refer to source-to-destination and inbound counts to destination-to-source, after independently proving both peers. ECS counters are scalar numeric carriers: insert when absent, preserve exactly when equal, and refuse conflicts atomically. Keep observation records and windows distinct even when values are equal. No totals, timestamps, units, role assignments or duration conversions are inferred. Cumulative and proxy traffic are separate owners and are not projected by this rule. Full descriptive timespan consistency remains a separate qualification, not implied by field conversion.",
    records = import "network-traffic-records.ncl",
  }],
}
