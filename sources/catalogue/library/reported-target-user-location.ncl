# The source-owned LDAP projector carries the reported location inside the User.
let reference = import "catalogue/finding-body/users/source-observations.ncl" in
let pool = "event.ecspect.user_source_observation" in
let inline = (std.record.get pool reference.fields).fields.user.fields.directory.fields.location in
let replace = fun key value record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = value} in
let keep_original = fun old supplied =>
  old & std.record.filter (fun key _ => !std.record.has_field key old) supplied in
let groups = fun record =>
  if std.record.has_field "not_together" record then record.not_together else [] in
{
  extend_schema = fun schema =>
    let owner = std.record.get pool schema.fields in
    let user = owner.fields.user in
    let directory = user.fields.directory in
    let location = directory.fields.location in
    let prior_groups = groups location in
    let introduced_groups = std.array.filter (fun group => !std.array.elem group prior_groups)
      (groups inline) in
    let extended = replace "not_together" (prior_groups @ introduced_groups)
      (replace "fields" (keep_original location.fields inline.fields) location) in
    let next_directory = replace "fields" (replace "location" extended directory.fields) directory in
    let next_user = replace "fields" (replace "directory" next_directory user.fields) user in
    let next_owner = replace "fields" (replace "user" next_user owner.fields) owner in
    replace "fields" (replace pool next_owner schema.fields) schema,
}
