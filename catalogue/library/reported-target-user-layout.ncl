# Admit the source's explicit target User alongside other event-owned User roles.
let reported = import "catalogue/finding-body/users/reported-user-layout.ncl" in
let pool = "event.ecspect.user_source_observation" in
let relationships = "event.ecspect.user_relationships" in
let role = "target_user" in
let branch = {forbidden = ["user.directory_supervision_ref"]} in
let from_event = {root = relationships, descend = [{field = "target_ref"}]} in
let replace = fun key value record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = value} in
let append_role = fun rule =>
  if std.record.has_field "allowed_values" rule
  then replace "allowed_values" (rule.allowed_values @ [role]) rule
  else rule in
{
  extend_reported_body = reported.extend_owner,
  extend_context_object = fun object => replace "fields" (std.array.map (fun field =>
    if field.path == "%{pool}.context" then append_role field else field
  ) object.fields) object,
  extend_relationship_object = fun object => replace "fields" (object.fields @ [{
    path = "%{relationships}.target_ref",
    type = "keyword",
    description = "Reference to the User explicitly reported as the target of this activity.",
  }]) object,
  extend_schema = fun schema =>
    let observation = std.record.get pool schema.fields in
    let marked = replace "context" (append_role observation.fields.context) observation.fields in
    let cases = observation.variant.cases & {"%{role}" = branch} in
    let variant = replace "cases" cases observation.variant in
    let selected = replace "variant" variant (replace "fields" marked observation) in
    let parent = if std.record.has_field relationships schema.fields
      then std.record.get relationships schema.fields
      else {cardinality = "scalar", fields = {}} in
    let source = replace "fields" (parent.fields & {target_ref = {cardinality = "scalar"}}) parent in
    let fields = replace relationships source (replace pool selected schema.fields) in
    let tree = schema.record_trees.source_user_occurrences in
    let previous = tree.nodes.variant in
    let roles = if std.is_record previous then previous.cases else [previous] in
    let nodes = replace "variant" {cases = roles @ [role]} tree.nodes in
    let owned = replace "roots" (tree.roots @ [{source = from_event}]) (replace "nodes" nodes tree) in
    let trees = replace "source_user_occurrences" owned schema.record_trees in
    let bindings = schema.record_references & {
      source_reported_target_user_ref = {
        source = from_event,
        target = {root = pool, variant = role},
        within = {kind = "target_reference", field = "parent_ref"},
      },
    } in
    replace "record_trees" trees (replace "record_references" bindings (replace "fields" fields schema)),
}
