# Keep the primary query identity in entity; reference it without copying values.
# Apply after source-specific schema composition, preserving every existing leaf.
let reference = fun source_field target_path native_kind => {
  source = {
    root = "ecspect.target.query",
    descend = [{field = source_field}],
  },
  target = {
    root = "entity",
    descend = std.array.map (fun segment => {field = segment}) target_path,
    value_type = native_kind,
  },
} in
fun definition =>
  let prior_schema = definition.schema in
  let original = prior_schema.fields in
  # entity.target is an existing array source anchor with separate occurrences.
  # Group scalar identity/relationship leaves; keep that array declaration once.
  let is_entity_child = fun name => std.string.is_match "^entity[.]" name && name != "entity.target" in
  let entity_children = std.record.from_array (std.array.map (fun name => {
    field = std.string.substring 7 (std.string.length name) name,
    value = std.record.get name original,
  }) (std.array.filter is_entity_child (std.record.fields original))) in
  let remaining_fields = std.record.filter (fun name _ => !(is_entity_child name)) original in
  (std.record.remove "schema" definition) & {
    schema = (std.record.remove "fields" prior_schema) & {
      fields = (std.record.remove "ecspect.target.query" remaining_fields) & {
        entity = {
          cardinality = "scalar",
          required = false,
          fields = entity_children,
        },
        "ecspect.target.query" = original."ecspect.target.query" & {
          cardinality = "scalar",
          fields = {
            uid_ref = {cardinality = "scalar"},
            name_ref = {cardinality = "scalar"},
            uid_numeric_ref = {cardinality = "scalar"},
          },
        },
      },
      record_references = {
        primary_query_uid = reference "uid_ref" ["id"] "string",
        primary_query_name = reference "name_ref" ["name"] "string",
        primary_query_uid_numeric = reference "uid_numeric_ref" ["raw.uid_numeric"] "number",
      },
      record_json_text = {query_data = {mode = "value_exact"}},
    },
  }
