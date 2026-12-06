# The primary query identity already lives in entity, unlike query observations.
let seed = import "datastore_activity_event_time.ncl" in
let factory = import "../library/query-info.ncl" in
let base = factory seed "records/datastore_activity_source_roots" "target_query" "ocsf.datastore_activity.query_info" in
let identity_link = fun identity => {
  binding = "primary_query_%{identity}",
  reference = "%{identity}_ref",
  owner = "entity",
  field = if identity == "name" then "name" else if identity == "uid" then "id" else "raw.uid_numeric",
} in
(std.record.remove "routes" (std.record.remove "rules" base)) & {
  routes = std.array.map (fun route =>
    if route.target.kind == "event" then
      (std.record.remove "target" route) & {
        target = (std.record.remove "profiles" route.target) & {profiles = []},
      }
    else route
  ) base.routes,
  rules = std.array.map (fun rule =>
    let member = rule.reference_route.owner_field in
    (std.record.remove "target_object" (std.record.remove "target_path" (std.record.remove "reference_route" rule))) & {
      target_path = "ecspect.target.query.%{member}",
      target_object = "objects/extensions/query_metadata",
      reference_route = {
        source_identity = "selected_object",
        anchor = "ecspect.target.query",
        links = [],
        owner_field = member,
        identity = [
          {source_field = "name", links = [identity_link "name"]},
          {source_field = "uid", links = [identity_link "uid"]},
        ],
        uid_numeric_identity = {encoding = "number", links = [identity_link "uid_numeric"]},
      },
    }
  ) base.rules,
}
