# Preserve the source's optional alternate Finding identifier alongside its UID.
{
  owner = fun definition =>
    let prior_schema = definition.schema in
    let prior_entity = prior_schema.fields.entity in
    let updated = (std.record.remove "fields" prior_entity) & {
      fields = prior_entity.fields & {
        "raw.uid_alt" = {cardinality = "scalar", raw_type = "keyword", min_length = 1},
      },
    } in
    (std.record.remove "schema" definition) & {
      schema = (std.record.remove "fields" prior_schema) & {
        fields = (std.record.remove "entity" prior_schema.fields) & {entity = updated},
      },
    },
  projection = fun declaration =>
    let group = declaration.fresh_records in
    let prior_records = group.records in
    (std.record.remove "fresh_records" declaration) & {
      fresh_records = (std.record.remove "records" (std.record.remove "meaning" group)) & {
        meaning = "Write the required Finding UID and a separately reported alternate Finding ID to the same new Entity, preserving source spelling and refusing an occupied Entity.",
        records = (std.record.remove "fields" prior_records) & {
          fields = prior_records.fields @ [{source = "uid_alt", target = "raw.uid_alt"}],
        },
      },
    },
}
