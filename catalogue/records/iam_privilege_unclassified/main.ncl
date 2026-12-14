# Admit classified IAM capability authorities on the selected reserved record.
let prior = import "../unclassified/main.ncl" in
let bundle = import "../../library/catalogue/finding-body/findings/permissions.ncl" in
let cloud_donor = import "../../library/catalogue/finding-body/cloud-contexts.ncl" in
let hosts = import "../../library/catalogue/finding-body/hosts/observations.ncl" in
let containers = import "../../library/catalogue/finding-body/containers.ncl" in
let entities = import "../../library/catalogue/finding-body/action-targets.ncl" in
let set = fun key value record => (std.record.remove key record) & {"%{key}" = value} in
let analysis = "event.ecspect.permission_analysis" in
let pool = "event.ecspect.analyzed_permissions" in
let policy_link = "event.ecspect.permission_policy_link" in
let entity_target = "entity.target" in
let class_role = "iam_permission_policy" in
let permissions = "entity.attributes.permissions" in
let fields = prior.schema.fields in

let add_permission = fun base field value =>
  set "fields" (base.fields & {"%{field}" = value}) base
in
let extend = fun at donor field =>
  add_permission fields."%{at}" field donor.fields."%{at}".fields."%{field}"
in
let entity = extend entity_target entities "attributes.permissions" in
let classified_policy = entities.fields."%{entity_target}".variant.cases."%{class_role}" in
# A forbidden child absent from this reserved owner cannot occur there.
let known_children = entity.fields & classified_policy.fields in
let deny = std.array.filter (fun field => std.record.has_field field known_children)
  classified_policy.forbidden in
let policy = set "forbidden" deny classified_policy in
let entity_variant = set "cases" (entity.variant.cases & {"%{class_role}" = policy}) entity.variant in
let host_target = add_permission fields.host.fields.target permissions
  hosts.fields."host.target".fields."%{permissions}" in
let prior_user = fields.user in
# Existing bindings name flattened fields such as effective.roles explicitly.
# Permission leaves already have flat declarations. Add their owner objects
# for the IAM owner references without redeclaring those leaves.
let user_role = {cardinality = "scalar"} in
let replacements = {
  cloud = extend "cloud" cloud_donor permissions,
  "cloud.origin" = extend "cloud.origin" cloud_donor permissions,
  "cloud.target" = extend "cloud.target" cloud_donor permissions,
  host = set "fields" (set "target" host_target fields.host.fields) fields.host,
  "%{entity_target}" = set "variant" entity_variant entity,
  user = set "fields" (prior_user.fields & {target = user_role, effective = user_role}) prior_user,
  orchestrator = add_permission fields.orchestrator permissions
    containers.fields."orchestrator.entity.attributes.permissions",
} in
let access = "event.ecspect.access_analysis" in
let accessor_fields = [
  "binding", "uid_ref", "alternate_uid_ref", "numeric_uid_ref", "name_ref",
  "full_name_ref", "email_ref", "mfa_device_assigned", "phone_number", "forward_address",
] in
let access_schema = bundle.fields."%{access}" in
let accessor_schema = access_schema.fields.accessors in
let restrict = fun names fields =>
  std.record.filter (fun key _ => std.array.elem key names) fields in
let selector = set "cases" {observed_identifiers = {}} accessor_schema.variant in
let accessor = accessor_schema
  |> set "fields" (restrict accessor_fields accessor_schema.fields)
  |> set "variant" selector
  |> set "any_of" (std.array.filter (fun fields =>
       std.array.all (fun field => std.array.elem field accessor_fields) fields
     ) accessor_schema.any_of)
  |> std.record.remove "dependent_values"
in
let access_analysis = add_permission
  (set "fields" (restrict ["access_level", "access_type", "condition"] access_schema.fields) access_schema)
  "accessors" accessor in
let accessor_bindings = [
  "accessor_uid_ref", "accessor_alternate_uid_ref", "accessor_numeric_uid_ref",
  "accessor_name_ref", "accessor_full_name_ref", "accessor_email_ref",
] in
let additions = {
  "%{access}" = access_analysis,
  "%{analysis}" = bundle.fields."%{analysis}",
  "%{pool}" = bundle.fields."%{pool}",
  "%{policy_link}" = bundle.fields."%{policy_link}",
  "host.entity.attributes.permissions" = hosts.fields."host.entity.attributes.permissions",
} in
let root_of = fun value =>
  if std.is_string value then value else value.root
in
let imported_refs = std.record.filter (fun _ ref =>
  std.array.elem (root_of ref.source) [analysis, pool]
) bundle.record_references in
let orchestrator_ref = imported_refs.analyzed_permission_orchestrator_values in
let attach_user_values = fun role refs =>
  let name = "analyzed_permission_%{role}_user_values" in
  let ref = refs."%{name}" in
  let path = "user.%{role}.%{permissions}" in
  let target = {root = path, value_type = ref.target.value_type} in
  set name (set "target" target ref) refs
in
let refs = set "analyzed_permission_orchestrator_values"
  (set "target" {
    root = "orchestrator",
    descend = [{field = permissions}],
    value_type = orchestrator_ref.target.value_type,
  } orchestrator_ref) imported_refs
  |> attach_user_values "effective"
  |> attach_user_values "target"
in
let unchanged = std.record.filter (fun key _ => !(std.record.has_field key replacements)) fields in
let schema = prior.schema
  |> set "fields" (unchanged & replacements & additions)
  |> set "record_references" (prior.schema.record_references & refs & restrict accessor_bindings bundle.record_references)
  |> set "record_links" (prior.schema.record_links & {"%{policy_link}" = bundle.record_links."%{policy_link}"})
in
set "schema" schema prior
