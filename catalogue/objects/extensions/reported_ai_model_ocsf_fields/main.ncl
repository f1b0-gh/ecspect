{"name"="reported_ai_model_ocsf_fields","instantiated_as"="reported_ai_model","roles"=["target"],"state_graph"=false} & {
  fields = []
    @ (std.array.filter (fun field => std.array.elem field.path ["ecspect.target.reported_ai_model.ai_provider","ecspect.target.reported_ai_model.name","ecspect.target.reported_ai_model.uid","ecspect.target.reported_ai_model.uid_numeric","ecspect.target.reported_ai_model.version"]) (import "../ai_model_observation/source.ncl").fields),
}
