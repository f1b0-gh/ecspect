let declaration = (
let previous = (
{"name"="ai_model_observation","instantiated_as"="ai_model_observation","roles"=["target"],"state_graph"=false,"fields"=[{"path"="ecspect.target.ai_model_observation.binding","type"="keyword","allowed_values"=["request","response"],},{"path"="ecspect.target.ai_model_observation.name_ref","type"="keyword",},{"path"="ecspect.target.ai_model_observation.gen_ai_provider_ref","type"="keyword",},{"path"="ecspect.target.ai_model_observation.organization_ref","type"="keyword",},{"path"="ecspect.target.ai_model_observation.service_provider_ref","type"="keyword",},{"path"="ecspect.target.ai_model_observation.provider_evidence_ref","type"="keyword",}],}

) in
let new = import "../../../library/network-file-reported-context.ncl" in
new.extend_object "ai_model_observation" previous

) in
std.record.remove "fields" declaration & {
  fields = std.array.filter (fun field => field.type != "object") declaration.fields,
}
