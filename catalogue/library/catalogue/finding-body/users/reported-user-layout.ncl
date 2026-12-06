let metadata = import "reported-user-metadata.ncl" in
let account = import "reported-account.ncl" in
let root_path = "event.ecspect.user_source_observation" in
let user_path = "%{root_path}.user" in
let leaf_definitions = fun prefix => fun types =>
  std.array.map (fun {field, value} => {path = "%{prefix}.%{field}", type = value})
    (std.record.to_array types) in
let account_types = std.record.filter (fun field _ => !(std.string.is_match "^tags[.]" field)) account.native_types in
let tag_types = std.record.filter (fun field _ => std.string.is_match "^tags[.]" field) account.native_types in
{
  extend_user_object = fun prior =>
    (std.record.remove "fields" prior)
    & {fields = prior.fields @ leaf_definitions user_path metadata.native_types},
  extend_account_object = fun prior =>
    let marker = "%{user_path}.account.identity_layout" in
    let extended = std.array.map (fun leaf =>
      if leaf.path == marker then
        (std.record.remove "allowed_values" leaf) & {allowed_values = leaf.allowed_values @ [account.layout]}
      else leaf
    ) prior.fields in
    (std.record.remove "fields" prior)
    & {fields = extended @ leaf_definitions "%{user_path}.account" account_types},
  tags_object = {
    name = "source_user_reported_account_tags",
    instantiated_as = "tags",
    roles = ["target"],
    state_graph = false,
    within = ["user_source_observation", "source_user_observation", "source_user_account"],
    fields = leaf_definitions "%{user_path}.account" tag_types,
  },
  extend_owner = fun owner =>
    let root = std.record.get root_path owner.fields in
    let person = root.fields.user in
    let old_account = person.fields.account in
    let reported_fields = std.record.fields account.case.fields in
    let layouts = std.record.map (fun _ prior =>
      (std.record.remove "forbidden" prior) & {forbidden = prior.forbidden @ reported_fields}
    ) old_account.variant.cases & {
      "%{account.layout}" = account.case,
    } in
    let new_account = (std.record.remove "fields" (std.record.remove "variant" old_account)) & {
      fields = old_account.fields & account.case.fields,
      variant = (std.record.remove "cases" old_account.variant) & {cases = layouts},
    } in
    let new_user = (std.record.remove "fields" (std.record.remove "not_together" person)) & {
      fields = (std.record.remove "account" person.fields) & metadata.fields & {account = new_account},
      not_together = person.not_together @ metadata.not_together,
    } in
    let new_root = (std.record.remove "fields" root) & {
      fields = (std.record.remove "user" root.fields) & {user = new_user},
    } in
    (std.record.remove "fields" owner) & {
      fields = (std.record.remove root_path owner.fields) & {"%{root_path}" = new_root},
    },
}
