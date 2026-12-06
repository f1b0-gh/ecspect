let base = import "before-reported-script-activity.ncl" in
(std.record.remove "fields" base) & {
  fields = base.fields @ [{
    path = "ecspect.target.script.language",
    type = "keyword",
    description = "Script language from the reported source type code.",
  }],
}
