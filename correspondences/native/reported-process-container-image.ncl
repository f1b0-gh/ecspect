fun declaration =>
  let fresh = declaration.fresh_records in
  let previous = fresh.records in
  let parent = previous.direct_parent in
  let enable_image = fun projection => projection & {image_projection = true} in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = std.record.remove "direct_parent" (std.record.remove "container_projection" previous) & {
        container_projection = enable_image previous.container_projection,
        direct_parent = (std.record.remove "container_projection" parent) & {
          container_projection = enable_image parent.container_projection,
        },
      },
    },
  }
