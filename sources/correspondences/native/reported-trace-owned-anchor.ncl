# Retain native Trace arrays and require an unambiguous original UID.
fun declaration =>
(std.record.remove "rules" declaration) & {
  rules = std.array.map (fun rule =>
    let prior = rule.reference_route in
    let identity =
      if rule.source_value_field == "flags" then "selected_object_with_presence" else prior.source_identity
    in (std.record.remove "reference_route" rule) & {
      reference_route = (std.record.remove "source_identity" prior) & {
        source_identity = identity,
        repeated_local_anchor = true,
      },
    }
  ) declaration.rules,
}
