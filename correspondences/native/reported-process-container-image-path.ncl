fun declaration =>
  let fresh = declaration.fresh_records in
  let previous = fresh.records in
  let parent = previous.direct_parent in
  let enable_path = fun projection => projection & {image_path = true} in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = std.record.remove "direct_parent" (std.record.remove "container_projection" previous) & {
        container_projection = enable_path previous.container_projection,
        direct_parent = (std.record.remove "container_projection" parent) & {
          container_projection = enable_path parent.container_projection,
        },
      },
    },
  }
