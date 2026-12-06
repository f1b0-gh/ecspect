# Keep a source label separately only when a recognized code owns sub_type.
let root = "entity.target" in
let variant_name = "network_interface" in
let name = "ecspect.network_interface.source.reported_type" in
let kind = "ecspect.network_interface.source.type_kind_ref" in
let label = "ecspect.network_interface.source.type_label_ref" in
let put = fun key => fun value => fun record => (std.record.remove key record) & {"%{key}" = value} in
{
  field = "%{root}.%{name}",
  schema = fun donor =>
    let owner = donor.fields."%{root}" in
    let branch = owner.variant.cases."%{variant_name}" in
    let typed = put "fields" (branch.fields & {"%{name}" = {cardinality = "scalar"}}) branch in
    let required = put "dependent_any_of" (typed.dependent_any_of & {"%{name}" = [[kind]]}) typed in
    let exclusive = put "not_together" (required.not_together @ [[name, label]]) required in
    let updated = put "cases" (put variant_name exclusive owner.variant.cases) owner.variant in
    put "fields" (put root (put "variant" updated owner) donor.fields) donor,
  metadata = fun donor => put "fields" (donor.fields @ [{path = "%{root}.%{name}", type = "keyword"}]) donor,
}
