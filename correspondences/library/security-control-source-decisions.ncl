let model = import "../../catalogue/library/security-control-source-decisions.ncl" in
let pair = fun name description => {
  operation = "paired_enumeration",
  source_field = "%{name}_id",
  source_label_field = name,
  target_path = "event.ecspect.security_control.%{if name == "action" then "reported_decision" else name}",
  target_label_path = "event.ecspect.security_control.%{name}_label",
  target_unmapped_path = "event.ecspect.security_control.%{name}_unmapped_code",
  target_object = "objects/extensions/security_control",
  known_values = std.record.get name model.source_values,
  require_other_label = true,
  target_validation = "supplied_context",
  meaning = description,
} in
fun declaration_id seed => {
  format_version = 1,
  id = declaration_id,
  source = seed.source,
  routes = seed.routes,
  rules = [
    pair "action" "Preserve the producer's security control decision and its reported label independently of event classification and disposition.",
    pair "disposition" "Preserve the producer's reported control result and label independently of event classification and decision.",
  ],
}
