let source = import "source.ncl" in
std.record.remove "fields" source & {
  fields = std.array.filter (fun field => !std.array.elem field.path ["ecspect.target.reported_delegation.created_time","ecspect.target.reported_delegation.created_time_dt","ecspect.target.reported_delegation.issuer_uid","ecspect.target.reported_delegation.parent_uid","ecspect.target.reported_delegation.uid"]) source.fields,
}
