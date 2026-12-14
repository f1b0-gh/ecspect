let donor = import "script_activity_count.ncl" in
let vocabulary = import "../../catalogue/library/reported-script-types.ncl" in
{
  format_version = 1,
  id = "ocsf.script_activity.reported_script",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/script_activity_source_roots",
    } else route
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_script",
    meaning = "Construct the reported target script and its UTF-8 content. The script type comes from the source code and label. Preserve the reported truncation flag and retain other source evidence separately.",
    records = {
      source_path = ["script"],
      source_object = "script",
      target_collection = "ecspect.target.script",
      target_shape = "scalar",
      require_source = true,
      fields = [{source = "script_content.value", target = "content"}],
      booleans = [{source = "script_content.is_truncated", target = "content_is_truncated"}],
      enumerations = [{
        source = "type_id",
        source_label = "type",
        target = "language",
        target_label = "type_label",
        target_unmapped = "unmapped_type_code",
        known_values = vocabulary.known_values,
        require_other_label = true,
      }],
      linked_records = [],
    },
  },
}
