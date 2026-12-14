fun declaration =>
  let route_size = fun file =>
    let updated = std.array.map (fun member =>
      if member.source == "size"
      then member & {
        selection = {
          discriminator = "type",
          equals = "file",
          otherwise = "ecspect.details.reported_data_bytes",
        },
      }
      else member
    ) file.integers in
    (std.record.remove "integers" file) & {integers = updated}
  in
  let fresh = declaration.fresh_records in
  let original = fresh.records in
  let parent = original.direct_parent in
  let primary_links = std.array.map (fun link =>
    if link.binding == "process_file" then route_size link else link
  ) original.linked_records in
  let parent_links = std.array.map (fun link =>
    if link.binding == "parent_process_file" then route_size link else link
  ) parent.linked_records in
  let updated_parent = (std.record.remove "linked_records" parent) & {
    linked_records = parent_links,
  } in
  let updated_records = (std.record.remove "direct_parent"
    (std.record.remove "linked_records" original)) & {
    linked_records = primary_links,
    direct_parent = updated_parent,
  } in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {records = updated_records},
  }
