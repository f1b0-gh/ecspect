# Reuse the membership fields while giving the target User its own group role.
let shared = import "catalogue/finding-body/group-membership-layout.ncl" in
let manager = import "catalogue/finding-body/manager-membership-layout.ncl" in
let finding = import "catalogue/finding-body/groups.ncl" in
let finding_binding = "source_user_finding_assignee_member_groups" in
let target_binding = "source_user_target_member_groups" in
let target_group = "target_user_member_group" in
let pool = "event.ecspect.user_source_observation" in
let replace = fun key value record =>
  std.record.remove key record & {"%{key}" = value} in
let expression = shared & {
  group_role | force = target_group,
  reference = {
    source.variant | force = "target_user",
    target.variant | force = target_group,
  },
} in
let bind_target_group = fun link =>
  if link.binding == finding_binding then
    replace "scope" ["ecspect.context.role", target_group]
      (replace "binding" target_binding link)
  else link in
let choose_credential_collection = fun link =>
  if link.binding == "source_process_user_programmatic_credential_refs" then
    replace "inline_reference" (link.inline_reference & {select_named_target = true}) link
  else bind_target_group link in
let choose_credential_uid_collection = fun link =>
  if link.binding == "source_process_user_credential_uid_ref" then
    link & {select_named_target = true}
  else link in
{
  binding = target_binding,
  layout = expression,
  retarget = bind_target_group,
  extend_declaration = fun declaration =>
    let groups = std.array.map (fun group =>
      let records = group.records in
      let linked = replace "linked_records" (std.array.map choose_credential_collection records.linked_records) records in
      let selected = replace "scalar_attachments" (std.array.map choose_credential_uid_collection records.scalar_attachments) linked in
      replace "records" selected group
    ) declaration.source_owned_groups in
    replace "source_owned_groups" groups declaration,
  extend_group_context = fun object =>
    replace "fields" (std.array.map (fun field =>
      if field.path == "group.ecspect.context.role" then
        replace "allowed_values" (field.allowed_values @ [target_group]) field
      else field
    ) object.fields) object,
  extend_schema = fun schema =>
    let observation = std.record.get pool schema.fields in
    let old_cases = observation.variant.cases in
    let cases = replace "target_user" (old_cases.target_user & expression.owner_case)
      (replace "related_manager" (old_cases.related_manager & manager.owner_case) old_cases) in
    let owned = replace "variant" (replace "cases" cases observation.variant) observation in
    let groups = schema.fields.group in
    let donor = finding.fields.group in
    let group_cases = groups.variant.cases & {
      "%{target_group}" = donor.variant.cases.finding_assignee_member_group,
      related_manager_member_group = donor.variant.cases.related_manager_member_group,
    } in
    let fields = if std.record.has_field "domain" groups.fields then groups.fields
      else groups.fields & {domain = donor.fields.domain} in
    let group = replace "variant" (replace "cases" group_cases groups.variant)
      (replace "fields" fields groups) in
    let rules = schema.record_references & {
      "%{target_binding}" = expression.reference,
      source_user_related_manager_member_groups = manager.reference,
    } in
    replace "fields" (replace pool owned (replace "group" group schema.fields))
      (replace "record_references" rules schema),
}
