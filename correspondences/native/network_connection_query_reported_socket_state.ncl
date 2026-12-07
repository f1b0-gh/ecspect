let seed = import "network_connection_query_whois_connection_state.ncl" in
{
  format_version = 1,
  id = "ocsf.network_connection_query.reported_socket_state",
  source = seed.source,
  routes = seed.routes,
  rules = [{"operation"="paired_enumeration","source_field"="state_id","source_label_field"="state","target_path"="ecspect.target.network.socket_state","target_label_path"="ecspect.target.network.socket_state_label","target_unmapped_path"="ecspect.target.network.socket_state_unmapped_code","target_object"="objects/extensions/network_state_metadata","target_validation"="supplied_context","known_values"=[{"source_id"=1,"target_value"="established"},{"source_id"=2,"target_value"="syn_sent"},{"source_id"=3,"target_value"="syn_recv"},{"source_id"=4,"target_value"="fin_wait_1"},{"source_id"=5,"target_value"="fin_wait_2"},{"source_id"=6,"target_value"="time_wait"},{"source_id"=7,"target_value"="closed"},{"source_id"=8,"target_value"="close_wait"},{"source_id"=9,"target_value"="last_ack"},{"source_id"=10,"target_value"="listen"},{"source_id"=11,"target_value"="closing"}],"require_other_label"=true,"meaning"="Preserve the producer's observed TCP socket state and its supplied label. Preserve Unknown (0) and Other (99) as explicit source codes. Other requires its producer-specific label. The connection query's result remains independently supplied."}],
}
