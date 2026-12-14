fun declaration =>
  let fresh = declaration.fresh_records in
  let records = fresh.records in
  let uid_layout = records.identity in
  let typed = (std.record.remove "identity" records) & {
    identity = uid_layout & {alternate_uuid = true},
    integers = [{source = "pid", target = "pid", integer_t = true}],
  } in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {records = typed},
  }
