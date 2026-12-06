# The legacy source list is independent of the reported Process Entity ancestry.
fun declaration =>
  let fresh = declaration.fresh_records in
  let declared_records = fresh.records in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = (std.record.remove "fields" declared_records) & {
        fields = declared_records.fields @ [{
          source = "lineage",
          target = "ecspect.parentage.lineage_paths",
          source_encoding = {kind = "text_array"},
        }],
      },
    },
  }
