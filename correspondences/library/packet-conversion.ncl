fun {seed, conversion_id, domain} => {
  format_version = seed.format_version,
  id = conversion_id,
  source = seed.source,
  routes = std.array.map (fun route =>
    let selected = if std.record.has_field "source_identities" route then
      std.record.remove "source_identities" route else route in
    (std.record.remove "target" selected) & {
    target = if route.target.kind == "event" then
      (std.record.remove "profiles" route.target) & {
        profiles = ["profiles/%{domain}/packet_source_context"],
      }
    else {kind = "record", definition = "records/packet_source_unclassified"},
  }) seed.routes,
  rules = [],
  fresh_records = import "packet-records.ncl",
}
