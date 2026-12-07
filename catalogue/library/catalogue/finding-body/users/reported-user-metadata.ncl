# Source facts carried by the assigned-user observation.
# OCSF supplies an integer as reported by the source. It supplies no method
# or scale, so this fact cannot select an ECS static, calculated or normalized
# user risk score. It also does not describe the finding event's risk.
let scalar = {cardinality = "scalar"} in
{
  fields = {
    domain = scalar,
    risk_label = scalar,
    risk_code = scalar,
    score_as_reported = scalar,
    score_as_reported_decimal = scalar & {lexical = "integer_decimal"},
    type_label = scalar,
    type_code = scalar,
  },
  not_together = [["score_as_reported", "score_as_reported_decimal"]],
  native_types = {
    domain = "keyword",
    risk_label = "keyword",
    risk_code = "long",
    score_as_reported = "long",
    score_as_reported_decimal = "keyword",
    type_label = "keyword",
    type_code = "long",
  },
  source_fields = {
    domain = ["domain"],
    risk_level = ["risk_label"],
    risk_level_id = ["risk_code"],
    risk_score = ["score_as_reported", "score_as_reported_decimal"],
    type = ["type_label"],
    type_id = ["type_code"],
  },
}
