let base = import "main.before-reported-clipboard.ncl" in
(std.record.remove "fields" base) & {fields = base.fields @ [{"path"="event.ecspect.clipboard.layout","type"="keyword"},{"path"="event.ecspect.clipboard.name","type"="keyword"},{"path"="event.ecspect.clipboard.item_refs","type"="keyword"}]}
