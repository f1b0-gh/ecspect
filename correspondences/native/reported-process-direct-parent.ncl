fun declaration =>
  let fresh = declaration.fresh_records in
  let declared_records = fresh.records in
  let native_parent_fields = ["name", "cmd_line", "path", "working_directory", "sandbox", "xattributes"] in
  let integer = fun rule => if rule.source == "pid" then rule & {
    decimal = {target = "ecspect.identity.pid_decimal", max_bytes = 32766},
  } else rule in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = declared_records & {
        direct_parent = {
          fields = std.array.filter (fun field => std.array.elem field.source native_parent_fields) declared_records.fields,
          integers = std.array.map integer declared_records.integers,
          date_pairs = declared_records.date_pairs,
          identity = declared_records.identity,
        },
      },
    },
  }
