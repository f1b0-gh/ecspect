let vocabulary = import "reported-script-types.ncl" in
fun body =>
let previous = body.fields in
let owner = previous."ecspect.target.script" in
let code = previous."ecspect.target.script.unmapped_type_code" in
let label = previous."ecspect.target.script.type_label" in
let retained = std.record.remove "ecspect.target.script"
  (std.record.remove "ecspect.target.script.unmapped_type_code"
    (std.record.remove "ecspect.target.script.type_label" previous)) in
(std.record.remove "fields" body) & {
  fields = retained & {
    "ecspect.target.script" = (std.record.remove "fields" owner) & {
      fields = owner.fields & {
        language = {cardinality = "scalar", allowed_values = std.array.map (fun v => v.target_value) vocabulary.known_values},
        unmapped_type_code = code,
        type_label = label,
      },
    },
  },
}
