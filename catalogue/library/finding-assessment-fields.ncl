# Select existing incident constraints without restating their definitions.
fun profile =>
let names = [
  "event.ecspect.finding_context.priority",
  "event.ecspect.finding_context.priority_label",
  "event.ecspect.finding_context.unmapped_priority_code",
  "event.ecspect.finding_context.verdict",
  "event.ecspect.finding_context.verdict_label",
  "event.ecspect.finding_context.unmapped_verdict_code",
  "event.ecspect.finding_context.suspected_breach",
] in
let selected = fun key => std.array.elem key names in
{
  fields = std.record.filter (fun key _ => selected key) profile.schema.fields,
  not_together = std.array.filter (fun pair => std.array.all selected pair) profile.schema.not_together,
  dependent_values = std.array.filter (fun condition => selected condition.field) profile.schema.dependent_values,
}
