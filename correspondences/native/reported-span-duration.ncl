# Keep the producer's duration on the Span proved by the original Trace reference.
fun seed =>
let anchor = std.array.first seed.rules in
let operands = std.record.filter (fun key _ => std.array.elem key [
  "source_field", "source_descend", "source_object", "target_object", "witnesses", "reference_witnesses",
]) anchor in
(std.record.remove "id" (std.record.remove "rules" seed)) & {
  id = "ocsf.%{seed.source.class}.reported_span_duration",
  rules = [operands & {
    operation = "object_nonnegative_integer",
    association_id = "reported_span_duration",
    source_value_field = "duration",
    target_path = "span.ecspect.context.duration_ms",
    forbidden_target_fields = [],
    meaning = "Copy the reported nonnegative signed 64-bit millisecond duration to the original identified span. Retain the independent native Trace reference and the source's existing timestamp requirements.",
  }],
}
