let seed = import "security_finding_status.ncl" in {
  format_version = 1, id = "ocsf.security_finding.reported_state", source = seed.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "event" then
      (std.record.remove "target" route) & {target = (std.record.remove "profiles" route.target) & {
        profiles = route.target.profiles @ ["profiles/findings/reported_finding_state"],
      }}
    else route) seed.routes,
  rules = [{
    operation = "paired_enumeration", source_field = "state_id", source_label_field = "state",
    target_path = "ecspect.target.finding.status", target_label_path = "ecspect.target.finding.state_label",
    target_unmapped_path = "ecspect.target.finding.unmapped_state_code",
    target_object = "objects/extensions/finding_metadata",
    target_validation = "supplied_context", require_other_label = true,
    known_values = [
      {source_id = 1, target_value = "new"}, {source_id = 2, target_value = "in_progress"},
      {source_id = 3, target_value = "suppressed"}, {source_id = 4, target_value = "resolved"},
    ],
    meaning = "Preserve the required reported security-finding state independently of this event's activity and outcome. Zero is explicit Unknown; Other requires a nonblank source label. Suppressed preserves the source's reviewed false-positive lifecycle state without inferring a separate verdict. Resolved does not rewrite event.outcome. Missing state_id is refused even when a label is supplied; a conflicting independently supplied native status is refused atomically.",
  }],
}
