# These facts belong to the same reported process as the identity. The path
# describes its executable. The namespace PID stays separate from the OS PID.
fun declaration =>
  let fresh = declaration.fresh_records in
  let records = fresh.records in
  let qualified = (std.record.remove "fields" (std.record.remove "integers" records)) & {
    fields = records.fields @ [
      {source = "name", target = "name"},
      {source = "cmd_line", target = "command_line"},
      {source = "path", target = "executable"},
      {source = "working_directory", target = "working_directory"},
      {source = "sandbox", target = "ecspect.details.sandbox"},
    ],
    integers = records.integers @ [
      {source = "namespace_pid", target = "vpid", integer_t = true},
    ],
  } in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {records = qualified},
  }
