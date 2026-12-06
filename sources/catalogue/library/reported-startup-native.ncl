let layouts = import "startup-reported-enums.ncl" in
let set = fun key value record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = value} in
let primary_members = [
  "id", "name", "raw.uid_numeric", "relationships.administers.entity.id",
  "relationships.depends_on.entity.id", "relationships.owns.entity.id",
  "relationships.supervises.entity.id",
] in
let with_primary_entity = fun schema =>
  let members = std.array.fold_left (fun acc member =>
    acc & {"%{member}" = schema.fields."entity.%{member}"}
  ) {} primary_members in
  let retained = std.array.fold_left (fun acc member =>
    std.record.remove "entity.%{member}" acc
  ) schema.fields primary_members in
  set "fields" (retained & {entity = {
    cardinality = "scalar", required = true, fields = members,
  }}) schema
in
let prepare_state = fun previous =>
  let outer = previous.schema.variant in
  let ordinary = outer.untagged in
  let projection = ordinary.variant in
  let alternatives = ordinary.one_of in
  let subjects = {
    "entity.target" = ordinary.fields."entity.target",
    file = ordinary.fields.file,
    process = ordinary.fields.process,
    service = ordinary.fields.service,
  } in
  let with_subjects = fun branch => set "fields" (branch.fields & subjects) branch in
  let legacy = set "one_of" alternatives (with_subjects projection.untagged) in
  let restricted = {
    legacy = set "one_of" alternatives (with_subjects projection.cases.legacy),
    reported = set "not_together" (projection.cases.reported.not_together @ [
      ["entity.target","file"], ["entity.target","process"], ["entity.target","service"],
      ["file","process"], ["file","service"], ["process","service"],
    ]) (with_subjects projection.cases.reported),
  } in
  let branches = projection |> set "untagged" legacy |> set "cases" restricted in
  let ordinary = set "variant" branches (std.record.remove "one_of" ordinary) in
  let schema = set "variant" (set "untagged" ordinary outer) previous.schema in
  set "schema" (with_primary_entity schema) previous
in
let prepare_reserved = fun previous =>
  let variant = layouts.variant
    |> std.record.remove "untagged"
    |> set "required" true
    |> set "cases" {reported = layouts.variant.cases.reported} in
  let prior_fields = previous.schema.fields in
  let entity = prior_fields.entity in
  let name = set "required" true entity.fields.name in
  let selected = set "fields" (set "name" name entity.fields) entity in
  let retained = if std.record.has_field "entity.name" prior_fields then
    std.record.remove "entity.name" prior_fields else prior_fields in
  let fields = set "entity" selected retained in
  let selected_schema = previous.schema
    |> set "fields" (fields & layouts.selector_fields)
    |> set "record_references" (std.record.remove "primary_job_creator_user_ref" previous.schema.record_references)
    |> set "variant" variant in
  {record = "startup_item_query_reported", schema = selected_schema}
in
{select_reported = prepare_state, reserved = prepare_reserved}
