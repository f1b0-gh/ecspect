let donor = import "clipboard_activity_count.ncl" in
{
  format_version = 1,
  id = "ocsf.clipboard_activity.reported_clipboard",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/reported_clipboard_source_context",
    } else route
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_clipboard",
    meaning = "Construct the reported clipboard subject and retain its optional name and ordered content items. Preserve an explicitly empty content list and keep text and binary representations separate.",
    records = {
      source_path = ["clipboard"],
      source_object = "clipboard",
      target_collection = "event.ecspect.clipboard",
      target_shape = "scalar",
      require_source = true,
      scope = ["layout", "reported"],
      fields = [{source = "name", target = "name"}],
      linked_records = [{
        source = "contents",
        source_record = "clipboard_item",
        source_array = true,
        target_collection = "ecspect.target.clipboard_item",
        scope = ["source_context", "reported"],
        binding = "reported_clipboard_contents",
        inline_reference = {source = "event.ecspect.clipboard.item_refs"},
        fields = [
          {source = "mime_type", target = "mime_type"},
          {source = "clipboard_native_type", target = "native_type"},
          {source = "string_data", target = "string_data"},
          {source = "binary_data", target = "binary_data"},
        ],
        linked_records = [],
      }],
    },
  },
}
