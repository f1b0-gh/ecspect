let ecspect_shared_0 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let selection = import "../../../library/catalogue/finding-source-selections.ncl" in
# finding-lifecycle; complete fields and source-owned constraints.
{
  "fields" = {
    "ecspect.target.finding.status" = {
      "cardinality" = "scalar",
      "allowed_values" = selection.legacy_statuses,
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
  "one_of" = selection.legacy_one_of,
}
