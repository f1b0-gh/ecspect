# Creation and termination describe the selected process lifetime. Preserve
# each supplied representation and require agreement if both are reported.
fun declaration =>
  let fresh = declaration.fresh_records in
  let base_records = fresh.records in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = base_records & {
        date_pairs = [
          {source_millis = "created_time", source_datetime = "created_time_dt", target = "start"},
          {source_millis = "terminated_time", source_datetime = "terminated_time_dt", target = "end"},
        ],
      },
    },
  }
