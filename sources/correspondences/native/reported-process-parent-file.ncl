fun declaration =>
  let fresh = declaration.fresh_records in
  let previous = fresh.records in
  let file = std.array.at 0 (std.array.filter (fun rule => rule.binding == "process_file") previous.linked_records) in
  let parent_file = (std.record.remove "binding" (std.record.remove "inline_reference" file)) & {
    binding = "parent_process_file",
    inline_reference = {
      source = "process.parent.ecspect.details.file_ref",
      select_named_target = true,
    },
  } in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = (std.record.remove "direct_parent" previous) & {
        direct_parent = previous.direct_parent & {linked_records = [parent_file]},
      },
    },
  }
