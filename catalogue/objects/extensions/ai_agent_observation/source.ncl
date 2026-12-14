let declaration = (
let previous = (
{"name"="ai_agent_observation","instantiated_as"="ai_agent_observation","roles"=["target"],"state_graph"=false,"fields"=[{"path"="ecspect.target.ai_agent_observation.native_ref","type"="keyword",},{"path"="ecspect.target.ai_agent_observation.uid_ref","type"="keyword",},{"path"="ecspect.target.ai_agent_observation.uid_numeric_ref","type"="keyword",},{"path"="ecspect.target.ai_agent_observation.name_ref","type"="keyword",},{"path"="ecspect.target.ai_agent_observation.version_ref","type"="keyword",},{"path"="ecspect.target.ai_agent_observation.instance_uid","type"="keyword",},{"path"="ecspect.target.ai_agent_observation.framework","type"="keyword","allowed_values"=["native","langchain","autogen","crewai"],},{"path"="ecspect.target.ai_agent_observation.framework_label","type"="keyword",},{"path"="ecspect.target.ai_agent_observation.framework_unresolved","type"="keyword","allowed_values"=["unknown","other"],},{"path"="ecspect.target.ai_agent_observation.model_ref","type"="keyword",},{"path"="ecspect.target.ai_agent_observation.charter_ref","type"="keyword",},{"path"="ecspect.target.ai_agent_observation.binding","type"="keyword","allowed_values"=["gen_ai_performer","primary_service","origin_service","target_service","primary_entity","target_entity"],},{"path"="ecspect.target.ai_agent_observation.agent_kind","type"="keyword","allowed_values"=["generative","non_generative"],},{"path"="ecspect.target.ai_agent_observation.non_generative_version","type"="keyword",},{"path"="ecspect.target.ai_agent_observation.model_observation_ref","type"="keyword",}],}

) in
let new = import "../../../library/network-file-reported-context.ncl" in
new.extend_object "ai_agent_observation" previous

) in
std.record.remove "fields" declaration & {
  fields = std.array.filter (fun field => field.type != "object") declaration.fields,
}
