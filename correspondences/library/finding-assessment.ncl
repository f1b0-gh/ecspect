# Reported incident-profile annotations do not reclassify the finding.
let prefix = "event.ecspect.finding_context" in
let owner = "objects/extensions/finding_source_context" in
let pair = fun field values explanation => {
  operation = "paired_enumeration",
  source_field = "%{field}_id",
  source_label_field = field,
  target_path = "%{prefix}.%{field}",
  target_label_path = "%{prefix}.%{field}_label",
  target_unmapped_path = "%{prefix}.unmapped_%{field}_code",
  target_object = owner,
  require_other_label = true,
  target_validation = "supplied_context",
  known_values = values,
  meaning = explanation,
} in
fun seed declaration_id => {
  format_version = 1,
  id = declaration_id,
  source = seed.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "event" then
      (std.record.remove "target" route) & {
        target = (std.record.remove "profiles" route.target) & {
          profiles = route.target.profiles @ ["profiles/findings/findings_incident_profile_context"],
        },
      }
    else route
  ) seed.routes,
  rules = [
    pair "priority" [
      {source_id = 1, target_value = "low"},
      {source_id = 2, target_value = "medium"},
      {source_id = 3, target_value = "high"},
      {source_id = 4, target_value = "critical"},
    ] "Reported urgency and relative importance of the incident or finding. This is not impact, severity, risk, confidence or event.outcome. Retain observed captions and explicit Unknown/Other codes; Other needs a nonblank source label. Missing is absent, including when no incident annotation was supplied. The selected native incident-context profile admits these annotations without changing the independently supplied finding class or activity. Original metadata.profiles is retained but this field projection does not validate the complete source profile.",
    pair "verdict" [
      {source_id = 1, target_value = "false_positive"},
      {source_id = 2, target_value = "true_positive"},
      {source_id = 3, target_value = "disregard"},
      {source_id = 4, target_value = "suspicious"},
      {source_id = 5, target_value = "benign"},
      {source_id = 6, target_value = "test"},
      {source_id = 7, target_value = "insufficient_data"},
      {source_id = 8, target_value = "security_risk"},
      {source_id = 9, target_value = "managed_externally"},
      {source_id = 10, target_value = "duplicate"},
    ] "Incident verdict explicitly reported by the source. No event outcome, resolution status, action, confidence or impact is inferred. Retain supplied captions and explicit Unknown/Other codes; Other requires a nonblank source label. Missing remains absent. These are incident-profile annotations (or native incident attributes); their presence does not turn another finding class into an incident. Complete source-profile compliance remains outside this field-family projection.",
    {
      operation = "identity_boolean",
      source_field = "is_suspected_breach",
      target_path = "%{prefix}.suspected_breach",
      target_object = owner,
      meaning = "Preserve the source analytics determination that a potential breach was found, distinguishing false from absent. A true value does not confirm a breach or justify a verdict, urgency, impact or event outcome. The original source profile and other unconverted facts remain retained.",
    },
  ],
}
