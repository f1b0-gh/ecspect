# Reprepare every target on the new pin. API Activity gains List in 1.10.
let target = import "../../../reference/ocsf/1.10.0.provenance.ncl" in
let previous_source = std.contract.from_predicate (fun source =>
  source.version == "1.9.0" &&
  source.nickel_sha256 == "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee"
) in
let with_list = fun routes =>
  let single | std.contract.from_predicate (fun values => std.array.length values == 1) =
    std.array.filter (fun route =>
      route.source_activities == [2] && route.target.kind == "event" &&
      route.target.definition == "events/cloud/api_activity" && route.target.activity == "read"
    ) routes in
  let read_route = std.array.at 0 single in
  let list_target = std.record.remove "activity" read_route.target & { activity = "list" } in
  let list_route = std.record.remove "source_activities" (std.record.remove "target" read_route) &
    { source_activities = [5], target = list_target } in
  std.array.concat routes [list_route]
in
fun previous =>
  let decl = (import "upgrade-domains.ncl") ((import "upgrade-owned.ncl") previous) in
  let old | previous_source = decl.source in
  std.record.remove "routes" (std.record.remove "source" decl) & {
    routes = if old.class == "api_activity" then with_list decl.routes else decl.routes,
    source = {
      version = target.version,
      nickel_sha256 = target.nickel_sha256,
      class = old.class,
      class_uid = old.class_uid,
    },
  }
