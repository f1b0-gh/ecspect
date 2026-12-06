{"name"="reported_ai_agent_ocsf_fields","instantiated_as"="reported_ai_agent","roles"=["target"],"state_graph"=false} & {
  fields = []
    @ (std.array.filter (fun field => std.array.elem field.path ["ecspect.target.reported_ai_agent.instance_uid","ecspect.target.reported_ai_agent.name","ecspect.target.reported_ai_agent.type","ecspect.target.reported_ai_agent.type_id","ecspect.target.reported_ai_agent.uid","ecspect.target.reported_ai_agent.uid_numeric","ecspect.target.reported_ai_agent.version"]) (import "../ai_agent_observation/source.ncl").fields),
}
