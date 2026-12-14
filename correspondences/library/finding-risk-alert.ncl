# Reported risk is independent of impact, urgency, confidence and outcome.
fun seed declaration_id => {
  format_version = 1,
  id = declaration_id,
  source = seed.source,
  routes = seed.routes,
  rules = [{
    operation = "paired_enumeration",
    source_field = "risk_level_id", source_label_field = "risk_level",
    target_path = "event.ecspect.security_control.risk_level",
    target_label_path = "event.ecspect.security_control.risk_level_label",
    target_unmapped_path = "event.ecspect.security_control.risk_unmapped_code",
    target_object = "objects/extensions/security_control",
    target_validation = "supplied_context", require_other_label = true,
    known_values = [
      {source_id = 0, target_value = "info"},
      {source_id = 1, target_value = "low"},
      {source_id = 2, target_value = "medium"},
      {source_id = 3, target_value = "high"},
      {source_id = 4, target_value = "critical"},
    ],
    meaning = "Preserve the source risk assessment. Code zero is the known Info level, not Unknown, absent, an unmapped code or a score. Other (99) requires the source-specific label. Do not infer severity, impact, urgency, confidence, lifecycle state or event outcome. The numerical risk score and detailed risk explanation need their own conversions; this field-family projection does not certify a complete finding.",
  }, {
    operation = "identity_boolean", source_field = "is_alert",
    target_path = "event.ecspect.security_control.is_alert",
    target_object = "objects/extensions/security_control",
    meaning = "Preserve the explicitly reported alertable-signal flag, distinguishing false from absent. Do not infer it from risk, severity, disposition or activity; do not rewrite event.kind, action or outcome. In legacy security findings this is a security_control profile attribute. Full source-profile compliance remains separate from this projection.",
  }],
}
