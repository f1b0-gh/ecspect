# Reported contributing facts are separate from finding creation and collection.
let boundary = fun source target explanation => {
  operation = "paired_timestamp_millis",
  source_field = source,
  source_datetime_field = "%{source}_dt",
  target_path = "ecspect.target.finding.%{target}",
  target_object = "objects/extensions/finding_metadata",
  meaning = explanation,
} in
fun seed declaration_id => {
  format_version = 1,
  id = declaration_id,
  source = seed.source,
  routes = seed.routes,
  rules = [
    boundary "start_time" "first_seen" "The earliest event or finding reported to have contributed to this finding or incident. Preserve the optional epoch milliseconds or datetime alias as one exact instant; both must agree when present. This is not the first-generation time, activity occurrence, collection time or ingestion time. No missing boundary, duration or aggregation count is inferred. Native first_seen is scoped to this independently identified finding; nested finding_info observations require separate occurrence-aware mappings.",
    boundary "end_time" "last_seen" "The most recent event or finding reported to have contributed to this finding or incident. Preserve the optional epoch milliseconds or datetime alias as one exact instant; both must agree when present. This is not resolution, modification, activity occurrence, collection or ingestion time. Missing remains absent. The two reported boundaries are projected independently; this field-family conversion does not certify complete source-event or interval consistency. A conflicting existing native boundary is refused.",
  ],
}
