# Add ordered flags and reported duration to the original Trace time projection.
fun timestamps =>
let base = std.array.first timestamps.rules in
let owner = base.reference_route.anchor in
let rule = fun source target => {
  association_id = "trace_%{source}",
  source_field = base.source_field,
  source_descend = base.source_descend,
  source_object = base.source_object,
  source_value_field = source,
  target_path = "%{owner}.%{target}",
  target_object = base.target_object,
  witnesses = [],
  reference_route = (std.record.remove "owner_field" base.reference_route) & {
    owner_field = target,
  },
} in
let flags = (rule "flags" "flags") & {
  operation = "object_text",
  target_kind = "keyword",
  target_validation = "supplied_context",
  target_encoding = "array",
  source_encoding = {kind = "text_array"},
  meaning = "Keep producer-reported Trace flags in order with duplicates and empty arrays preserved on the Trace proved by its original UID reference.",
} in
let duration = (rule "duration" "duration_ms") & {
  operation = "object_nonnegative_integer",
  forbidden_target_fields = [],
  meaning = "Copy the nonnegative duration reported in milliseconds to the same independently identified Trace. This source value is retained verbatim and is not derived from the boundaries.",
} in
(std.record.remove "rules" (std.record.remove "id" timestamps)) & {
  id = "ocsf.%{timestamps.source.class}.reported_trace_metadata",
  rules = timestamps.rules @ [flags, duration],
}
