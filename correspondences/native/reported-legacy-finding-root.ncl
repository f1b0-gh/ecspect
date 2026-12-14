let donor = import "security_finding_count.ncl" in
let primary = (import "required-finding-info.ncl") donor in
{
  format_version = primary.format_version,
  id = "ocsf.security_finding.reported_finding",
  source = primary.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/reported_legacy_finding_source_context",
    } else route
  ) primary.routes,
  rules = [],
  fresh_records = {
    id = "reported_legacy_finding",
    meaning = "Construct the primary Security Finding from its required reported UID and title. Keep its exact source spelling and provenance as the legacy Finding object. Refuse an occupied native entity and retain other reported source members in the conversion diagnostics.",
    records = (std.record.remove "source_path"
      (std.record.remove "source_object" (std.record.remove "fields" primary.fresh_records.records))) & {
      source_path = ["finding"],
      source_object = "finding",
      fields = [
        {source = "uid", target = "id"},
        {source = "title", target = "display_name"},
      ],
    },
  },
}
