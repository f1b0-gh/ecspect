let declaration = (
let previous = (
{"name"="delegation_context","instantiated_as"="delegation","roles"=["target"],"state_graph"=false,"fields"=[{"path"="event.ecspect.delegation.uid","type"="keyword",},{"path"="event.ecspect.delegation.issuer_uid","type"="keyword",},{"path"="event.ecspect.delegation.parent_uid","type"="keyword",},{"path"="event.ecspect.delegation.created_time_millis","type"="long",},{"path"="event.ecspect.delegation.created_time_dt","type"="keyword",}],}

) in
let new = import "../../../library/network-file-reported-context.ncl" in
new.extend_object "delegation_context" previous

) in
std.record.remove "fields" declaration & {
  fields = std.array.filter (fun field => field.type != "object") declaration.fields,
}
