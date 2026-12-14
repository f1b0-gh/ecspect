# OCSF reports organization and organizational-unit facts on the same User.
let owner_layout = import "reported-proxy-owner-layout.ncl" in
let shared = import "../catalogue/finding-body/organizations.ncl" in
let user_pool = "event.ecspect.user_source_observation" in
let user_role = "reported_proxy_owner" in
let back = "ecspect.context.proxy_user_ref" in
let scalar = {cardinality = "scalar"} in
let rows = [
  {role = "proxy_user_organization", donor = "associated_organization", field = "proxy_organization_ref"},
  {role = "proxy_user_organization_unit", donor = "organizational_unit", field = "proxy_organization_unit_ref"},
] in
let user_route = {root = user_pool, variant = user_role} in
let replace = fun key value record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = value} in
let get = fun name definition fallback =>
  if std.record.has_field name definition then std.record.get name definition else fallback in
let extend_allowed = fun type_rule =>
  if std.record.has_field "allowed_values" type_rule
  then replace "allowed_values" (type_rule.allowed_values @ std.array.map (fun row => row.role) rows) type_rule
  else type_rule in
let add_fields = fun fields prior =>
  replace "fields" (get "fields" prior {} & fields) prior in
let forbid_back = fun prior =>
  replace "forbidden" (get "forbidden" prior [] @ [back]) prior in
let forwards = std.array.fold_left (fun fields row => fields & {"%{row.field}" = scalar}) {} rows in
let deny_forwards = fun prior =>
  replace "forbidden" (get "forbidden" prior [] @ std.record.fields forwards) prior in
let cases = std.array.fold_left (fun definitions row =>
  let prototype = std.record.get row.donor shared.fields.organization.variant.cases in
  definitions & {"%{row.role}" = add_fields {"%{back}" = scalar & {required = true}} prototype}
) {} rows in
let refs = std.array.fold_left (fun bindings row =>
  let placement = {root = "organization", variant = row.role} in
  bindings & {
    "reported_%{row.role}" = {
      source = user_route & {descend = [{field = row.field}]},
      target = placement,
      within = {kind = "target_reference", field = back},
    },
    "reported_%{row.role}_owner" = {
      source = placement & {descend = [{field = back}]},
      target = user_route,
      within = {kind = "target_reference", field = row.field},
    },
  }
) {} rows in
let append_user_fields = fun base =>
    replace "fields" (base.fields @ std.array.map (fun row => {
      path = "%{user_pool}.%{row.field}", type = "keyword",
      description = "Reference to the %{row.donor} facts reported for this exact Proxy User.",
    }) rows) base in
let append_organization_schema = fun base =>
    let users = std.record.get user_pool base.fields in
    let user_cases = std.record.map (fun tag branch =>
      if tag == user_role then add_fields forwards branch else deny_forwards branch) users.variant.cases in
    let user_variant = replace "cases" user_cases users.variant in
    let user_variant = if std.record.has_field "untagged" user_variant
      then replace "untagged" (deny_forwards user_variant.untagged) user_variant else user_variant in
    let user_observations = replace "variant" user_variant (add_fields forwards users) in
    let organizations = base.fields.organization in
    let fields = replace "ecspect.context.role"
      (extend_allowed organizations.fields."ecspect.context.role") organizations.fields in
    let variant = organizations.variant in
    let tagged = replace "cases" ((std.record.map (fun _ prior => forbid_back prior) variant.cases) & cases) variant in
    let scoped = if std.record.has_field "untagged" tagged
      then replace "untagged" (forbid_back tagged.untagged) tagged else tagged in
    let pool = replace "variant" scoped (replace "fields" (fields & {"%{back}" = scalar}) organizations) in
    replace "record_references" (base.record_references & refs)
      (replace "fields" (replace user_pool user_observations (replace "organization" pool base.fields)) base) in
{
  projection = rows,
  extend_user_authority = append_user_fields,
  user_authority = fun original => append_user_fields (owner_layout.authority original),
  organization_authority = fun original => replace "fields"
    ((std.array.map (fun field => if field.path == "organization.ecspect.context.role"
      then extend_allowed field else field) original.fields)
      @ [{path = "organization.%{back}", type = "keyword",
        description = "Reference to the Proxy User who supplied this organization or unit."}]) original,
  extend_schema = append_organization_schema,
  schema = fun original => append_organization_schema (owner_layout.schema original),
}
