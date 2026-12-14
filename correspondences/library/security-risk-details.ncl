# A source explanation is free text, not a normalized risk label or a pointer.
fun seed declaration_id => {
  format_version = 1,
  id = declaration_id,
  source = seed.source,
  routes = seed.routes,
  rules = [{
    operation = "identity_string",
    source_field = "risk_details",
    target_path = "event.ecspect.security_control.risk_details",
    target_kind = "wildcard",
    target_object = "objects/extensions/security_control",
    meaning = "Preserve the source-provided risk explanation exactly, including case, whitespace, empty text and Unicode. This free text is neither a reference identifier nor a normalized risk label, score, event reason or original event payload. Do not infer risk level, alertability, activity, outcome, finding lifecycle or aircraft facts. Absence stays absent; null and nontext values are refused. Complete source-event and source-profile compliance remain separate from this projection.",
  }],
}
