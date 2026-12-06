# Transport of the source unmapped object; its properties are not normalized.
{
  format_version = 1,
  fields = { "event.ecspect.original.unmapped_json" = { cardinality = "scalar" } },
  record_json_text = {
    original_event_unmapped = {
      source = "event.ecspect.original.unmapped_json",
      mode = "object_exact",
    },
  },
}
