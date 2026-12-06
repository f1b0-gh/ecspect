let donor = import "event_log_actvity_reported_scalar_fields.ncl" in
let metadata = "objects/extensions/event_log_metadata" in
{
  format_version = 1,
  id = "ocsf.event_log_actvity.target_log_evidence",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/event_log_actvity_source_roots",
    } else route
  ) donor.routes,
  rules = [
    {
      operation = "identity_string",
      source_field = "log_name",
      target_path = "entity.name",
      target_object = "objects/native/event_log",
      meaning = "Preserve the name of the log targeted by the activity as reported.",
    },
    {
      operation = "identity_string",
      source_field = "log_provider",
      target_path = "ecspect.target.event_log.provider",
      target_object = metadata,
      meaning = "Preserve the reported logging provider targeted by the activity.",
    },
    {
      operation = "paired_enumeration",
      source_field = "log_type_id",
      source_label_field = "log_type",
      target_path = "ecspect.target.event_log.type",
      target_label_path = "ecspect.target.event_log.type_label",
      target_unmapped_path = "ecspect.target.event_log.unmapped_type_code",
      target_object = metadata,
      require_other_label = true,
      known_values = [
        {source_id = 1, target_value = "os"},
        {source_id = 2, target_value = "application"},
      ],
      meaning = "Preserve the target log type and any supplied label. Retain Unknown and Other as reserved source codes. Other requires its source-specific label.",
    },
  ],
}
