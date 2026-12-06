let source = import "source.ncl" in
std.record.remove "fields" source & {
  fields = std.array.filter (fun field => !std.array.elem field.path ["ecspect.target.reported_ai_agent.instance_uid","ecspect.target.reported_ai_agent.name","ecspect.target.reported_ai_agent.type","ecspect.target.reported_ai_agent.type_id","ecspect.target.reported_ai_agent.uid","ecspect.target.reported_ai_agent.uid_numeric","ecspect.target.reported_ai_agent.version"]) source.fields,
}
