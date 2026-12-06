let base = import "main.before-reported-kernel.ncl" in
(std.record.remove "fields" base) & {
  fields = base.fields @ [
    {path = "ecspect.target.kernel.name", type = "keyword", description = "Name of the reported kernel object."},
    {path = "ecspect.target.kernel.kind", type = "keyword", description = "Reported kernel object type."},
  ],
}
