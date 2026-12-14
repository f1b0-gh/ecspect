let direct = import "direct-fields.ncl" in
std.record.remove "fields" direct & {
  fields = direct.fields @ []
    @ (std.array.filter (fun field => std.array.elem field.path ["ecspect.target.reported_ai_agent.ai_model.ai_provider","ecspect.target.reported_ai_agent.ai_model.name","ecspect.target.reported_ai_agent.ai_model.uid","ecspect.target.reported_ai_agent.ai_model.uid_numeric","ecspect.target.reported_ai_agent.ai_model.version"]) (import "../ai_agent_observation/nested-source.ncl").fields),
}
