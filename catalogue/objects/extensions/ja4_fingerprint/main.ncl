let source = import "source.ncl" in
std.record.remove "fields" source & {
  fields = std.array.filter (fun field => !std.array.elem field.path ["ecspect.target.reported_ja4.section_a","ecspect.target.reported_ja4.section_b","ecspect.target.reported_ja4.section_c","ecspect.target.reported_ja4.section_d","ecspect.target.reported_ja4.type","ecspect.target.reported_ja4.type_id","ecspect.target.reported_ja4.value"]) source.fields,
}
