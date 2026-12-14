# Reuse the reported Job's existing route and separately owned occurrence lists.
let type_pair = fun names => {
  source = "type_id",
  source_label = "type",
  target = "type",
  target_label = "type_label",
  target_unmapped = "unmapped_type_code",
  require_other_label = false,
  label_policy = "preserve_reported",
  known_values = std.array.map_with_index (fun index value => {
    source_id = index + 1,
    target_value = value,
  }) names,
} in
let placements = {
  action = {
    id = "reported_job_actions",
    kinds = ["com_handler", "execute", "email", "show_message"],
    fields = [
      {source = "cmd_line", target = "command_line"},
      {source = "working_directory", target = "working_directory"},
      {source = "com_class_uuid", target = "com_class_id"},
    ],
  },
  trigger = {
    id = "reported_job_triggers",
    kinds = ["boot", "schedule", "event"],
    fields = [
      {source = "event_codes", target = "event_codes", source_encoding = {kind = "text_array"}},
      {source = "log_sources", target = "log_sources", source_encoding = {kind = "text_array"}},
    ],
  },
} in
fun donor placement =>
let setting = placements."%{placement}" in
{
  format_version = 1,
  id = "ocsf.%{donor.source.class}.%{setting.id}",
  source = donor.source,
  routes = donor.routes,
  rules = [],
  fresh_records = {
    id = setting.id,
    meaning = "Project reported Job %{placement} occurrences in order under the native primary Job reference, preserving the original label and reserved codes.",
    records = {
      source_path = ["job", "job_%{placement}s"],
      source_object = "job_%{placement}",
      target_collection = "ecspect.target.job_%{placement}",
      fields = setting.fields,
      enumerations = [type_pair setting.kinds],
      linked_records = [],
      root_reference_list = {
        binding = "primary_job_%{placement}_refs",
        field = "ecspect.target.job.%{placement}_refs",
        inverse_field = null,
      },
    },
  },
}
