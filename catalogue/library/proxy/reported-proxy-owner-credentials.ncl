# The scalar identifier and the ordered programmatic credentials are separate facts.
let credential = import "finding-assignee/credential-projection.ncl" in
let user_pool = "event.ecspect.user_source_observation" in
let entity_pool = "entity.target" in
let user_role = "reported_proxy_owner" in
let backlink = "ecspect.context.proxy_user_ref" in
let scalar = {cardinality = "scalar"} in
let proposals = [
  {role = "proxy_user_credential_uid", forward = "proxy_credential_uid_ref", field = scalar},
  {role = "proxy_user_programmatic_credential", forward = "proxy_programmatic_credential_refs", field = {cardinality = "array"}},
] in
let uid = std.array.at 0 proposals in
let programmatic = std.array.at 1 proposals in
let binding = fun row => "reported_%{row.role}" in
let user = {root = user_pool, variant = user_role} in
let replace = fun name value record =>
  (if std.record.has_field name record then std.record.remove name record else record)
  & {"%{name}" = value} in
let extend = fun field additions record =>
  replace field ((if std.record.has_field field record then std.record.get field record else {}) & additions) record in
let forbid = fun leaves case =>
  let prior = if std.record.has_field "forbidden" case then case.forbidden else [] in
  replace "forbidden" (prior @ leaves) case in
let variant = fun map_case map_untagged value =>
  let cases = replace "cases" (std.record.map map_case value.cases) value in
  if std.record.has_field "untagged" cases then replace "untagged" (map_untagged cases.untagged) cases else cases in
let build = fun f => std.array.fold_left (fun out row => out & f row) {} proposals in
let forwards = build (fun row => {"%{row.forward}" = row.field}) in
let owned_case = fun row entity =>
  let owner = {"%{backlink}" = scalar & {required = true}} in
  if row.role == uid.role then {fields = owner & {id = scalar & {required = true}}, forbidden = ["sub_type", "lifecycle.last_activity"]}
  else extend "fields" owner entity.variant.cases.credential in
let refs = build (fun row =>
  let credential_record = {root = entity_pool, variant = row.role} in
  {
    "%{binding row}" = {
      source = user & {descend = [{field = row.forward}]},
      target = credential_record,
      within = {kind = "target_reference", field = backlink},
    },
    "%{binding row}_owner" = {
      source = credential_record & {descend = [{field = backlink}]},
      target = user,
    } & (if row.role == uid.role then {within = {kind = "target_reference", field = row.forward}} else {}),
  }) in
{
  uid_only = replace "reference" "%{user_pool}.%{uid.forward}"
    (replace "binding" (binding uid) (credential.uid_only & {
      target_collection = entity_pool,
      scope = ["ecspect.context.role", uid.role],
      target_backlink = backlink,
    })),
  detailed = replace "inline_reference" {
    source = "%{user_pool}.%{programmatic.forward}",
    target_backlink = backlink,
    replay_original_list = true,
  } (replace "scope" ["ecspect.context.role", programmatic.role]
    (replace "binding" (binding programmatic) credential.detailed)),
  user_authority = fun original => replace "fields" (original.fields @ std.array.map (fun row => {
    path = "%{user_pool}.%{row.forward}", type = "keyword",
    description = "Reference to credentials reported for this exact Proxy User.",
  }) proposals) original,
  entity_authority = fun original =>
    let fields = std.array.map (fun field =>
      if field.path == "%{entity_pool}.ecspect.context.role"
      then replace "allowed_values" (field.allowed_values @ std.array.map (fun row => row.role) proposals) field
      else field) original.fields in
    replace "fields" (fields @ [{
      path = "%{entity_pool}.%{backlink}", type = "keyword",
      description = "Reference to the exact Proxy User who reported this credential occurrence.",
    }]) original,
  schema = fun original =>
    let users = std.record.get user_pool original.fields in
    let no_refs = forbid (std.record.fields forwards) in
    let user_cases = variant (fun name case => if name == user_role then extend "fields" forwards case else no_refs case) no_refs users.variant in
    let users = replace "variant" user_cases (extend "fields" forwards users) in
    let entities = std.record.get entity_pool original.fields in
    let no_owner = forbid [backlink] in
    let entity_cases = variant (fun _ case => no_owner case) no_owner entities.variant in
    let entity_cases = extend "cases" (build (fun row => {"%{row.role}" = owned_case row entities})) entity_cases in
    let entities = replace "variant" entity_cases (extend "fields" {"%{backlink}" = scalar} entities) in
    replace "record_references" (original.record_references & refs)
      (replace "fields" (replace user_pool users (replace entity_pool entities original.fields)) original),
}
