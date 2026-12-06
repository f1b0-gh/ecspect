# The finding's provider score is an exact signed integer, with no stated scale.
let root = "event.ecspect.security_control" in
let score = "reported_risk_score" in
let decimal = "reported_risk_score_decimal" in
let replace = fun key value record =>
  std.record.remove key record & {"%{key}" = value} in
{
  object_fields = [
    {path = "%{root}.%{score}", type = "long"},
    {path = "%{root}.%{decimal}", type = "keyword"},
  ],
  extend = fun schema =>
    let owner = std.record.get root schema.fields in
    let members = owner.fields & {
      "%{score}" = {cardinality = "scalar"},
      "%{decimal}" = {cardinality = "scalar", lexical = "integer_decimal"},
    } in
    let restricted = owner
      |> replace "fields" members
      |> replace "not_together" (owner.not_together @ [[score, decimal]]) in
    replace "fields" (replace root restricted schema.fields) schema,
}
