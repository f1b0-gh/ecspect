# Manager identifiers belong to the relay that reported the entire User tree.
let role = "proxy_related_manager" in
let identifier_leaves = [
  "uid_ref", "name_ref", "alternate_uid_ref", "numeric_uid_ref", "full_name_ref",
  "display_name_ref", "email_ref", "directory_employee_uid_ref",
  "directory_distinguished_name_ref", "directory_display_name_ref",
  "directory_email_refs",
] in
let replace = fun name value record =>
  (std.record.remove name record) & {"%{name}" = value} in
let reported_owner = fun root =>
  std.is_record root && std.record.has_field "source" root
  && std.is_record root.source && root.source.root == "related"
  && root.source.variant == "proxy_address"
  && root.source.descend == [{field = "ecspect.proxy.owner_user_ref"}] in
{
  schema = fun original =>
    let trees = original.record_trees in
    let tree = trees.source_user_occurrences in
    let members = std.array.map (fun field =>
      (std.record.get "reported_proxy_owner_%{field}" original.record_references).source.descend
    ) identifier_leaves in
    let roots = std.array.map (fun root =>
      if reported_owner root then root & {
        value_scope = {pool = "user", variants = {"%{role}" = members}},
      } else root
    ) tree.roots in
    replace "record_trees"
      (replace "source_user_occurrences" (replace "roots" roots tree) trees) original,
}
