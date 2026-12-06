# Pinned inclusive OCSF evidence minimum. Child bodies and links stay in Finding.
let selections = [{source="actor",target="actor_observation_ref",},{source="api",target="api_ref",},{source="connection_info",target="connection_info_ref",},{source="data",target="data_json",},{source="database",target="database_ref",},{source="databucket",target="databucket_ref",},{source="device",target="device_ref",},{source="dst_endpoint",target="dst_endpoint_ref",},{source="email",target="email_ref",},{source="file",target="file_ref",},{source="process",target="process_ref",},{source="query",target="query_ref",},{source="src_endpoint",target="src_endpoint_ref",},{source="url",target="url_ref",},{source="user",target="user_source_ref",},{source="job",target="job_ref",},{source="script",target="script_ref",},{source="reg_key",target="reg_key_ref",},{source="reg_value",target="reg_value_ref",},{source="win_service",target="win_service_ref",}] in
{
  fields = {
    "ecspect.target.finding_evidence" = {
      cardinality = "array",
      fields = std.array.fold_left
        (fun fields selection => fields & {"%{selection.target}" = {cardinality = "scalar"}})
        {} selections,
      any_of = std.array.map (fun selection => [selection.target]) selections,
    },
  },
}
