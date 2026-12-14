# Source-specific assessments; no inferred score, probability or risk.
let c = import "composition.ncl" in
let family = fun prefix meaning =>
  let level = "event.ecspect.finding_context.%{prefix}_confidence" in
  let label = "%{level}_label" in
  let code = "%{level}_unmapped_code" in
  let score = "%{level}_score" in
  let decimal = "%{level}_score_decimal" in
  {
    definitions = [
      {path = level, type = "keyword", allowed_values = ["low", "medium", "high"],
       description = "%{meaning} Explicit known source level; absence does not imply low confidence."},
      {path = label, type = "keyword",
       description = "%{meaning} Observed source label, including source-specific Other values."},
      {path = code, type = "long",
       description = "%{meaning} Explicit Unknown (0) or Other (99) source code; exclusive with a known level."},
      {path = score, type = "long",
       description = "%{meaning} Exact signed64 score on the source scale. No percentage range or relation to the level is assumed."},
      {path = decimal, type = "keyword",
       description = "%{meaning} Exact canonical signed integer text for a score outside signed64, exclusive with its numeric representation."},
    ],
    fields = {
      "%{level}" = {cardinality = "scalar", allowed_values = ["low", "medium", "high"]},
      "%{label}" = {cardinality = "scalar"},
      "%{code}" = {cardinality = "scalar", allowed_values = [0, 99]},
      "%{score}" = {cardinality = "scalar"},
      "%{decimal}" = {cardinality = "scalar", lexical = "integer_decimal", max_length = 32766},
    },
    not_together = [[level, code], [score, decimal]],
    dependent_values = [{field = code, equals = 99, any_of = [[label]]}],
  }
in
let analytic_family = family "analytic" "Confidence in the analytics that produced the finding." in
let incident_family = family "incident" "Summary confidence reported for the incident." in
let confidence_fields = c.fields {analytic = analytic_family.fields, incident = incident_family.fields} in
let definitions = analytic_family.definitions @ incident_family.definitions in
let remove_if_present = fun name record =>
  if std.record.has_field name record then std.record.remove name record else record
in
let previous_array = fun name record =>
  if std.record.has_field name record then std.record.get name record else []
in
{
  extend_object = fun prior =>
    if std.array.any (fun definition => std.record.has_field definition.path confidence_fields) prior.fields
    then "Duplicate confidence definition" | std.contract.from_predicate (fun _ => false)
    else (std.record.remove "fields" prior) & {fields = prior.fields @ definitions},
  extend_schema = fun prior =>
    (remove_if_present "dependent_values" (remove_if_present "not_together" (std.record.remove "fields" prior))) & {
      fields = c.fields {existing = prior.fields, confidence = confidence_fields},
      not_together = previous_array "not_together" prior @ analytic_family.not_together @ incident_family.not_together,
      dependent_values = previous_array "dependent_values" prior @ analytic_family.dependent_values @ incident_family.dependent_values,
    },
}
