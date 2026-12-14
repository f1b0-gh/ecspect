let seed = import "email_activity_whois.ncl" in
let extend = fun route =>
  let has_context = std.record.has_field "context" route in
  let previous = if has_context then route.context else [] in
  let retained = if has_context then std.record.remove "context" route else route in
  retained & {context = previous @ [{"path"="ecspect.target.email_source.source_class","predicate"="text_equals","value"="message"}]} in
{
  format_version = 1,
  id = "ocsf.email_activity.reported_scanning_host_direction",
  source = seed.source,
  routes = std.array.map extend seed.routes,
  rules = [{"operation"="paired_integer_enumeration","source_field"="direction_id","source_label_field"="direction","target_path"="ecspect.target.email_source.scanning_host_direction_code","target_label_path"="ecspect.target.email_source.direction_label","target_object"="objects/extensions/email_source_context","source_codes"=[0,1,2,3,4,99],"require_other_label"=true,"fallback"={"target_path"="ecspect.target.email_source.direction_unmapped_code","source_codes"=[0,99]},"meaning"="Preserve the producer's network-relative email direction code, including Local on the same device. Keep the label verbatim and use the explicit reserved code representation for Unknown and Other. A source-specific label is required for Other. The existing message source owner remains independently supplied."}],
}
