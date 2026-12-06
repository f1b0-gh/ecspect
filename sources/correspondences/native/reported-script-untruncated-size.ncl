# The reported size is a byte count. Preserve exact integers without rounding.
fun declaration =>
let group = declaration.fresh_records in
(std.record.remove "fresh_records" declaration) & {
  fresh_records = (std.record.remove "records" group) & {
    records = group.records & {
      integers = [{
        source = "script_content.untruncated_size",
        target = "content_untruncated_size",
        decimal = {target = "content_untruncated_size_decimal", max_bytes = 32766},
        nonnegative = true,
      }],
    },
  },
}
