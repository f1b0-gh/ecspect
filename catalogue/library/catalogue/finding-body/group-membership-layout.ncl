# Keep assigned-user memberships separate from the finding's assigned group.
let role = "finding_assignee_member_group" in
let owner_root = "event.ecspect.user_source_observation" in
let member = "member_group_refs" in
{
  group_role = role,
  owner_field = {path = "%{owner_root}.%{member}", type = "keyword"},
  owner_case = {fields."%{member}" = {cardinality = "array"}},
  other_owner_case = fun prior =>
    if std.record.has_field "forbidden" prior
    then (std.record.remove "forbidden" prior) & {forbidden = prior.forbidden @ [member]}
    else prior & {forbidden = [member]},
  reference = {
    source = {root = owner_root, variant = "finding_assignee", descend = [{field = member}]},
    target = {root = "group", variant = role},
  },
  group_case = fun provenance_case =>
    let typed = (std.record.remove "ecspect.group.privilege_layout" provenance_case.fields)
      & {"ecspect.group.privilege_layout" = {
        cardinality = "scalar",
        allowed_values = ["empty", "reported"],
      }} in
    (std.record.remove "fields" (std.record.remove "forbidden" provenance_case))
      & {fields = typed, forbidden = provenance_case.forbidden
        @ ["ecspect.group.privilege_refs", "ecspect.group.permission_owner_ref"]},
}
