# Aviation security-control fields share the same risk domain as findings.
# Keep flight classification and aircraft facts in the caller's qualified context.
fun seed declaration_id =>
let base = (import "finding-risk-alert.ncl") seed declaration_id in
(std.record.remove "rules" base) & {
  rules = std.array.map (fun rule =>
    (std.record.remove "meaning" rule) & {
      meaning = if rule.operation == "paired_enumeration" then
        "Preserve the explicitly reported aviation security-control risk. Zero is the known Info level; Other requires its source-specific label. Keep capture/record classification, aircraft, operator and location facts in the independently qualified context. Do not infer impact, risk score, confidence, event outcome or flight safety. The security_control source profile and the complete source event need separate admission."
      else
        "Preserve the explicitly reported aviation security-control alertable-signal flag, keeping false distinct from absence. Do not infer alertability from risk, activity or disposition, and do not rewrite event.kind or the independently supplied aircraft facts. Complete source-profile compliance remains separate from this field-family projection.",
    }) base.rules,
}
