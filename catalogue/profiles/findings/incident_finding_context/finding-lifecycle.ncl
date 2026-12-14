let ecspect_shared_0 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let selection = import "../../../library/catalogue/finding-source-selections.ncl" in
# finding-lifecycle; complete fields and source-owned constraints.
{
  "fields" = {
    "ecspect.target.finding.status" = {
      "cardinality" = "scalar",
      "allowed_values" = selection.incident_statuses,
    },
    "ecspect.target.finding.unmapped_status_code" = ecspect_shared_0,
    "ecspect.target.finding.unmapped_state_code" = ecspect_shared_0,
    "ecspect.target.finding.status_label" = {
      "cardinality" = "scalar",
    },
    "ecspect.target.finding.state_label" = {
      "cardinality" = "scalar",
    },
  },
  "not_together" = [
    ["ecspect.target.finding.status", "ecspect.target.finding.unmapped_status_code"],
    ["ecspect.target.finding.status", "ecspect.target.finding.unmapped_state_code"],
    ["ecspect.target.finding.unmapped_status_code", "ecspect.target.finding.unmapped_state_code"],
  ],
  "one_of" = selection.incident_one_of,
  "dependent_values" = selection.incident_other_label,
}
