let owner = "event.ecspect.clipboard" in
let collection = "ecspect.target.clipboard_item" in
let legacy = "%{owner}.source_present" in
let scalar = {cardinality = "scalar"} in
fun schema =>
let previous = schema.fields in
let items = previous."%{collection}" in
let without_items = std.record.remove collection previous in
let retained = if std.record.has_field legacy without_items
  then std.record.remove legacy without_items else without_items in
let presence = if std.record.has_field legacy previous
  then {"source_present" = previous."%{legacy}"} else {} in
(std.record.remove "fields" (std.record.remove "record_references" schema)) & {
  fields = retained & {
    "%{owner}" = scalar & {fields = presence & {
      layout = scalar & {allowed_values = ["reported"]},
      name = scalar,
      item_refs = {cardinality = "array"},
    }},
    "%{collection}" = (std.record.remove "fields" items) & {
      fields = items.fields & {source_context = scalar & {allowed_values = ["reported"]}},
      variant = {field = "source_context", required = false, untagged = {}, cases = {reported = {}}},
    },
  },
  record_references = schema.record_references & {
    reported_clipboard_contents = {
      source = {root = owner, descend = [{field = "item_refs"}]},
      target = {root = collection, variant = "reported"},
    },
  },
}
