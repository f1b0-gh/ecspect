fun donor => fun declaration =>
  let rule = std.array.at 0 (std.array.filter (fun rule =>
    std.record.has_field "source_field" rule && rule.source_field == "raw_data_hash"
  ) donor.rules) in
  let fresh = declaration.fresh_records in
  let declared_records = fresh.records in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = declared_records & {container_fingerprint = std.record.remove "operation" rule},
    },
  }
