{
  name = "reported_finding_state", classes = ["finding"],
  requirements = {format_version = 1, domain = "findings"},
  schema = {
    format_version = 1,
    fields = {
      "ecspect.target.finding.status" = {cardinality = "scalar", allowed_values = ["new", "in_progress", "suppressed", "resolved"]},
      "ecspect.target.finding.state_label" = {cardinality = "scalar"},
      "ecspect.target.finding.unmapped_state_code" = {cardinality = "scalar", allowed_values = [0,99]},
    },
    not_together = [["ecspect.target.finding.status", "ecspect.target.finding.unmapped_state_code"]],
    dependent_values = [{field = "ecspect.target.finding.unmapped_state_code", equals = 99,
      any_of = [["ecspect.target.finding.state_label"]]}],
  },
}
