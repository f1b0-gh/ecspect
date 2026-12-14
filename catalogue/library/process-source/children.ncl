# Complete existing source child occurrences. Native roles remain producer premises.
let process_root = "event.ecspect.process_source_observation" in
let reference = fun source_leaf native_target => {source = {root = process_root, descend = [{field = source_leaf}]}, target = native_target} in
{
  fields = {
    file_ref = {cardinality = "scalar"},
    container_ref = {cardinality = "scalar"},
    hosted_service_refs = {cardinality = "array"},
    ai_agent_ref = {cardinality = "scalar"},
    hosted_ai_agent_refs = {cardinality = "array"},
    loaded_module_refs = {cardinality = "array"},
  },
  references = {
    finding_process_occurrence_file = reference "file_ref" {root = "file", variant = {cases = ["source_file", "related_file"]}},
    finding_process_occurrence_container = reference "container_ref" {root = "ecspect.target.container_observation"},
    finding_process_occurrence_hosted_services = reference "hosted_service_refs" {root = "ecspect.target.service_observation"},
    finding_process_occurrence_ai_agent = reference "ai_agent_ref" {root = "ecspect.target.ai_agent_observation"},
    finding_process_occurrence_hosted_ai_agents = reference "hosted_ai_agent_refs" {root = "ecspect.target.ai_agent_observation"},
    finding_process_occurrence_loaded_modules = reference "loaded_module_refs" {root = "dll", variant = "loaded_module"},
  },
}
