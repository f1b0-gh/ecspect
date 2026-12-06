let base = import "main.before-reported-clipboard.ncl" in
(std.record.remove "fields" base) & {fields = base.fields @ [{"path"="ecspect.target.clipboard_item.source_context","type"="keyword"}]}
