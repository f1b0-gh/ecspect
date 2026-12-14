let base = import "../../records/unclassified/main.ncl" in
let extend = import "../../library/reported-clipboard-native-owner.ncl" in
{
  record = "reported_clipboard_source_context",
  deprecated = true,
  schema = extend base.schema,
}
