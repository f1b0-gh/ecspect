let connection_records_layout = import "network-connection-records.ncl" in
fun {seed, conversion_id} => {
  format_version = 1,
  id = conversion_id,
  source = seed.source,
  routes = std.array.map (fun route =>
    let previous = route.target in
    (std.record.remove "target" route) & {
      target = if previous.kind == "record"
        then {kind = "record", definition = "records/connection_unclassified"}
        else if previous.kind == "event"
          then (std.record.remove "profiles" previous) & {profiles = []}
          else previous,
    }
  ) seed.routes,
  rules = [],
  connection_records = {
    id = "connection_info",
    meaning = "Project the reported connection and session from the original Query or Remediation source. The pinned source class supplies no endpoint attributes. Anchor the conversion to the original typed source classification, reuse existing ECS network values only on exact agreement, and validate the complete native output and links.",
    records = connection_records_layout,
  },
}
