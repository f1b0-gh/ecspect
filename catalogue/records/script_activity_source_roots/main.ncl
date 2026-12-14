let base = import "../../records/unclassified/main.ncl" in
let component = import "../../events/endpoint/script/scripts.ncl" in
let script_owner = component.fields."ecspect.target.script" in
let inherited = std.record.remove "ecspect.target.script.type_label"
  (std.record.remove "ecspect.target.script.unmapped_type_code" base.schema.fields) in
{
  record = "script_activity_source_roots",
  deprecated = true,
  schema = (std.record.remove "fields" base.schema) & {
    fields = inherited & {
      "ecspect.target.script" = script_owner & {
        one_of = [["language"], ["unmapped_type_code"]],
      },
    },
  },
}
