# Each property belongs to the action or trigger occurrence that reported it.
fun declaration =>
let placements = {reported_job_actions = "action", reported_job_triggers = "trigger"} in
let placement = placements."%{declaration.fresh_records.id}" in
let owner = "ecspect.target.job_%{placement}" in
let records = declaration.fresh_records.records in
declaration & {
  fresh_records.records.linked_records | force = records.linked_records @ [{
    source = "properties",
    source_record = "key_value_object",
    source_array = true,
    target_collection = "%{owner}_property",
    scope = ["configuration_context", null],
    binding = "job_%{placement}_properties",
    inline_reference.source = "%{owner}.property_refs",
    fields = [
      {source = "name", target = "key"},
      {source = "value", target = "value"},
      {source = "values", target = "values", source_encoding = {kind = "text_array"}},
    ],
  }],
}
