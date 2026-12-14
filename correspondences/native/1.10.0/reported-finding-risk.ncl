# These 1.10 findings carry risk assessment directly on the class.
fun previous =>
  let definition = (import "upgrade-source.ncl") previous in
  let root = "event.ecspect.security_control" in
  let owner = "objects/extensions/security_control" in
  std.record.remove "rules" definition & {rules = definition.rules @ [
    {
      operation = "identity_string", source_field = "risk_details",
      target_path = "%{root}.risk_details", target_kind = "wildcard", target_object = owner,
      meaning = "Preserve the class-owned risk explanation exactly, including empty text and Unicode. It reports the finding's risk and supplies no evidence of an applied security control, incident, policy decision, or normalized risk level.",
    },
    {
      operation = "signed_integer_or_decimal", source_field = "risk_score",
      target_path = "%{root}.reported_risk_score", target_decimal_path = "%{root}.reported_risk_score_decimal",
      target_object = owner, max_decimal_bytes = 32766,
      meaning = "Preserve the source-reported signed integer on its original scale. Use a native long whenever representable and the exclusive bounded canonical decimal field otherwise. Neither a reference, a rounded floating-point score, nor normalized confidence is inferred.",
    },
  ]}
