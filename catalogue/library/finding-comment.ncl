# Preserve a source-level finding annotation independently of contextual notes.
{
  field = {path = "event.ecspect.finding_context.comment", type = "wildcard"},
  fields = {"event.ecspect.finding_context.comment" = {cardinality = "scalar"}},
}
