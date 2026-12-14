let seed = import "evidence_info_reported_status_code_live_evidence_source.ncl" in
let connection = import "../library/network-connection-records.ncl" in
{
  format_version = 1,
  id = "ocsf.evidence_info.query_evidence.connection_info",
  source = seed.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "state" then route else
    (std.record.remove "target" route) & {
      target = {kind = "record", definition = "records/evidence_info_source_roots"},
    }
  ) seed.routes,
  rules = [],
  connection_records = {
    id = "query_evidence_connection",
    meaning = "Attach the reported connection to its Network Connection query evidence occurrence. Preserve the original classification, connection and session facts and use the existing native references. Require exact agreement for preexisting network carriers. Validate the complete state and the link to the new observation before returning a result.",
    records = (std.record.remove "source_path" connection) & {
      source_path = ["query_evidence", "connection_info"],
    },
  },
}
