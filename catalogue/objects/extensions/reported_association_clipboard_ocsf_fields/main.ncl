let direct = import "direct-fields.ncl" in
std.record.remove "fields" direct & {
  fields = direct.fields @ [{"path"="ecspect.target.reported_association_clipboard.contents.binary_data","type"="keyword"},{"path"="ecspect.target.reported_association_clipboard.contents.clipboard_native_type","type"="keyword"},{"path"="ecspect.target.reported_association_clipboard.contents.mime_type","type"="keyword"},{"path"="ecspect.target.reported_association_clipboard.contents.string_data","type"="keyword"}],
}
