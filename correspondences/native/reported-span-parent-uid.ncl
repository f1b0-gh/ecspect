# Preserve the producer's parent identifier on the same independently witnessed span.
fun seed =>
let anchor = std.array.first seed.rules in
let rule = std.record.remove "meaning" (std.record.remove "association_id"
  (std.record.remove "target_path" (std.record.remove "source_value_field" anchor))) in
(std.record.remove "id" (std.record.remove "rules" seed)) & {
  id = "ocsf.%{seed.source.class}.reported_span_parent_uid",
  rules = [rule & {
    association_id = "reported_span_parent_uid",
    source_value_field = "parent_uid",
    target_path = "span.ecspect.context.parent_span_id",
    meaning = "Keep the reported parent span identifier on the span and trace already identified by the original context. This does not assert the existence of a parent span occurrence or create a new trace edge.",
  }],
}
