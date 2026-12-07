fun declaration =>
  let fresh = declaration.fresh_records in
  let previous = fresh.records in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = (std.record.remove "direct_parent" previous) & {
        container_projection = {binding = "process_container"},
        direct_parent = previous.direct_parent & {
          container_projection = {binding = "parent_process_container"},
        },
      },
    },
  }
