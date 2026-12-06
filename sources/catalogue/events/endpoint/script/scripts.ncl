# Keep the script type alternatives and the label dependency at their owner.
let body = (import "../../../library/reported-script-native-owner.ncl") ((import "../../../library/catalogue/script-body.ncl") true) in
let script = "ecspect.target.script" in
let owner = body.fields."%{script}" in
(std.record.remove "fields" body) & {
  fields = (std.record.remove script body.fields) & {
    "%{script}" = owner & {
      cardinality = "scalar",
      dependent_values = [
        {field = "unmapped_type_code", equals = 99, any_of = [["type_label"]]},
      ],
    },
  },
  any_of = {
    "script-kind-representation" = [
      ["entity.sub_type"],
      ["ecspect.target.script.language"],
      ["ecspect.target.script.unmapped_type_code"],
    ],
  },
}
