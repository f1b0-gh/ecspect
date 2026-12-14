# The reported OCSF impact score has a 0..100 domain; it is not inferred from level.
{
  name = "finding_impact_score",
  classes = ["finding"],
  requirements = {format_version = 1, domain = "findings"},
  schema = {
    format_version = 1,
    fields = {
      "event.ecspect.finding_context.impact_score" = {
        cardinality = "scalar",
        minimum = 0,
        maximum = 100,
      },
    },
  },
}
