# Rebuild the merged variant keys before adding the application case.
# Some State owners give the complete cases record higher merge priority.
let extend = import "actor-state-legacy-application.ncl" in
fun schema =>
let target = schema.fields."entity.target" in
let role_variant = (std.record.remove "cases" target.variant) & {cases = target.variant.cases} in
let composed = (std.record.remove "variant" target) & {variant = role_variant} in
extend ((std.record.remove "fields" schema) & {
  fields = (std.record.remove "entity.target" schema.fields) & {"entity.target" = composed},
})
