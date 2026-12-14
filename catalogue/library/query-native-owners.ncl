# Group native identity owners after source-specific schema composition.
# The query JSON conversion preserves exact values and rejects duplicate keys.
let group = fun flat parent child schema =>
  let leaf = std.record.get flat schema.fields in
  (std.record.remove "fields" schema) & {
    fields = (std.record.remove flat schema.fields) & {
      "%{parent}" = {
        cardinality = "scalar",
        required = if std.record.has_field "required" leaf then leaf.required else false,
        fields = { "%{child}" = leaf },
      },
    },
  }
in
fun definition =>
  (std.record.remove "schema" definition) & {
    schema = (group "span.id" "span" "id" (group "event.action" "event" "action" definition.schema)) & {
      record_json_text = {query_info_data = {mode = "value_exact"}},
    },
  }
