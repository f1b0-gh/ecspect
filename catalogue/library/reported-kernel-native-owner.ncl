let types = import "reported-kernel-types.ncl" in
let owner = "ecspect.target.kernel" in
let code = "%{owner}.unmapped_type_code" in
let label = "%{owner}.type_label" in
let name = "%{owner}.name" in
let kind = "%{owner}.kind" in
let reported = [[name, kind], [name, code]] in
let legacy = [["entity.name", "entity.sub_type"], ["entity.name", code]] in
let conflicts = [["entity.name", name], ["entity.sub_type", kind], [kind, code]] in
let with_members = fun schema =>
  let prior = schema.fields in
  let prior_owner = prior."%{owner}" in
  let retained = std.record.remove owner (std.record.remove code (std.record.remove label prior)) in
  retained & {
    "%{owner}" = (std.record.remove "fields" prior_owner) & {
      cardinality = "scalar",
      dependent_values = [
        {field = "unmapped_type_code", equals = 99, any_of = [["type_label"]]},
      ],
      fields = prior_owner.fields & {
        name = {cardinality = "scalar"},
        kind = {cardinality = "scalar", allowed_values = std.array.map (fun entry => entry.target_value) types},
        unmapped_type_code = prior."%{code}",
        type_label = prior."%{label}",
      },
    },
  }
in
{
  event = fun schema =>
    let dependencies = schema.dependent_any_of in
    (std.record.remove "fields" (std.record.remove "dependent_any_of" (std.record.remove "any_of" (std.record.remove "not_together" (std.record.remove "dependent_values" schema))))) & {
      fields = with_members schema,
      dependent_values = std.array.filter (fun dependency => dependency.field != code) schema.dependent_values,
      dependent_any_of = (std.record.remove owner dependencies) & {
        "%{owner}" = dependencies."%{owner}" @ reported,
      },
      any_of = schema.any_of @ [[owner]],
      not_together = schema.not_together @ conflicts,
    },
  inventory = fun schema =>
    let updated_fields = with_members schema in
    let dependencies = schema.dependent_any_of in
    (std.record.remove "fields" (std.record.remove "dependent_any_of" (std.record.remove "any_of" (std.record.remove "not_together" (std.record.remove "dependent_values" schema))))) & {
      dependent_values = std.array.filter (fun dependency => dependency.field != code) schema.dependent_values,
      fields = (std.record.remove "entity.name" updated_fields) & {
        "entity.name" = std.record.remove "required" updated_fields."entity.name",
      },
      dependent_any_of = dependencies & {"%{owner}" = legacy @ reported},
      any_of = legacy @ [[owner]],
      not_together = schema.not_together @ conflicts,
    },
}
