let previous = (
{"name"="event_ai_model_context","instantiated_as"="event","roles"=["target"],"state_graph"=false,"fields"=[{"path"="ecspect.target.event.ai_model_ref","type"="keyword",},{"path"="ecspect.target.event.ai_agent_ref","type"="keyword",},{"path"="ecspect.target.event.ai_model_observation_ref","type"="keyword",}],}

) in
let new = import "../../../library/network-file-reported-context.ncl" in
new.extend_object "event_ai_model_context" previous
