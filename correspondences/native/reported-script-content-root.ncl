fun declaration =>
let group = declaration.fresh_records in
(std.record.remove "fresh_records" declaration) & {
  fresh_records = (std.record.remove "records" group) & {
    records = group.records & {nested_source_root = "script_content"},
  },
}
