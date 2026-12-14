# The startup refinement repeats the entity role choice in its untagged branch.
let extend = import "actor-application-cohort.ncl" in
let replace = fun key replacement record =>
  (std.record.remove key record) & {"%{key}" = replacement}
in
fun schema =>
let selected = extend schema in
let fallback = selected.variant.untagged in
let target = fallback.fields."entity.target" in
let roles = replace "cases" (target.variant.cases & {application = {}}) target.variant in
let fields = replace "entity.target" (replace "variant" roles target) fallback.fields in
let owners = replace "untagged" (replace "fields" fields fallback) selected.variant in
replace "variant" owners selected
