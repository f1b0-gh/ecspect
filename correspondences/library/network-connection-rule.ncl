fun {seed, conversion_id} =>
let identities = std.array.map (fun pair => {
  source_path = [pair.source], source_object = "network_endpoint",
  target_owner = pair.target, when_present = ["connection_info"],
  witnesses = [
    {source_field="ip", target_field="ip", comparison="ip", anchor=true},
    {source_field="hostname", target_field="domain", comparison="text", anchor=true},
    {source_field="port", target_field="port", comparison="port", anchor=false},
  ],
  meaning = "Require original source and destination witnesses before attaching a connection observation to the primary network context. At least one IP or exact hostname must agree for each peer; every supplied witness must agree. No port-only identity, swapped peers, inferred NAT or search for an equal-valued owner.",
}) [{source="src_endpoint",target="source"},{source="dst_endpoint",target="destination"}] in
{
  format_version=1, id=conversion_id, source=seed.source,
  routes=std.array.map (fun route => (std.record.remove "target" route) & {
    source_identities=identities,
    target=if route.target.kind == "event" then
      (std.record.remove "profiles" route.target) & {profiles=[]}
    else {kind="record",definition="records/connection_unclassified"},
  }) seed.routes,
  rules=[],
  connection_records={
    id="connection_info",
    meaning="Preserve each reported connection fact and authenticated session occurrence. Keep Local direction distinct from internal traffic; retain unmapped codes and labels. Reuse ECS network carriers only after original endpoint identity admission, refuse conflicts, and append distinct connection/session owners even when identifiers equal existing values. Preserve exact integers, explicit false, timestamps, original-input retry and absent optionals. No proxy or endpoint payload is converted by this field family.",
    records=import "network-connection-records.ncl",
  },
}
