# Keep the producer's free-form dictionary with its exact Process occurrence.
fun declaration =>
  let fresh = declaration.fresh_records in
  let declared_records = fresh.records in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = (std.record.remove "fields" declared_records) & {
        fields = declared_records.fields @ [{
          source = "xattributes",
          target = "ecspect.details.extended_attributes_json",
          source_encoding = {kind = "json_value", object_only = true, max_bytes = 32766},
        }],
      },
    },
  }
