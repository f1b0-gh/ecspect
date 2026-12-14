let finding_risk = import "finding-risk-alert.ncl" in
fun seed declaration_id =>
  let definition = finding_risk seed declaration_id in
  let risk = std.array.filter (fun rule => rule.source_field == "risk_level_id") definition.rules in
  std.record.remove "rules" definition & {rules = risk}
