let seed = import "tunnel_activity_whois.ncl" in
{
  format_version = 1,
  id = "ocsf.tunnel_activity.reported_routing_scope",
  source = seed.source,
  routes = seed.routes,
  rules = [{"operation"="paired_enumeration","source_field"="tunnel_type_id","source_label_field"="tunnel_type","target_path"="event.ecspect.tunnel.routing_scope","target_label_path"="event.ecspect.tunnel.routing_scope_label","target_unmapped_path"="event.ecspect.tunnel.unmapped.routing_scope_code","target_object"="objects/extensions/tunnel_metadata","auxiliary_fields"={"unmapped_object"="objects/extensions/tunnel_unmapped"},"target_validation"="supplied_context","known_values"=[{"source_id"=1,"target_value"="split"},{"source_id"=2,"target_value"="full"}],"require_other_label"=true,"meaning"="Preserve the producer's split or full tunnel routing scope and supplied label. Unknown and Other retain their numeric source codes. Other requires its producer-specific label. The tunnel protocol and connection lifecycle remain independently supplied."}],
}
