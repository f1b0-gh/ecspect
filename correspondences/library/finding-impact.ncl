# Magnitude of harm is independent of urgency, confidence and event outcome.
fun seed declaration_id => {
  format_version = 1,
  id = declaration_id,
  source = seed.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "event" then
      (std.record.remove "target" route) & {
        target = (std.record.remove "profiles" route.target) & {
          profiles = route.target.profiles @ ["profiles/findings/finding_impact_score"],
        },
      }
    else route
  ) seed.routes,
  rules = [{
    operation = "paired_enumeration",
    source_field = "impact_id",
    source_label_field = "impact",
    target_path = "event.ecspect.finding_context.impact_level",
    target_label_path = "event.ecspect.finding_context.impact_label",
    target_unmapped_path = "event.ecspect.finding_context.unmapped_impact_code",
    target_object = "objects/extensions/finding_source_context",
    require_other_label = true,
    target_validation = "supplied_context",
    known_values = [
      {source_id = 1, target_value = "low"},
      {source_id = 2, target_value = "medium"},
      {source_id = 3, target_value = "high"},
      {source_id = 4, target_value = "critical"},
    ],
    meaning = "Magnitude of harm reported by the source, including the widespread scope of Critical. Preserve reported labels and explicit Unknown/Other codes without inferring urgency, likelihood, confidence, a score, or event.outcome. Other requires a nonblank source label. Subject identity, source family, classification and lifecycle activity remain independently supplied context. Absence remains absence; this field-family projection does not certify the whole finding.",
  }, {
    operation = "identity_nonnegative_integer",
    source_field = "impact_score",
    target_path = "event.ecspect.finding_context.impact_score",
    target_object = "objects/extensions/finding_source_context",
    meaning = "Preserve the independently reported integer impact score in the source domain 0 through 100 inclusive. The selected native profile (and the unclassified record constraint) enforces this range. Zero is observed, absence is not zero, and no score is inferred from impact level, urgency, risk, severity or confidence. An out-of-domain score is refused rather than encoded as a decimal fallback. Some source classes expose this attribute through the incident profile; full source-profile compliance remains outside this field-family projection.",
  }],
}
