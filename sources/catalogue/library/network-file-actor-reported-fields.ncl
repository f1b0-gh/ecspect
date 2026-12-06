let owner = "event.ecspect.actor_observation" in
let key = fun from into => {source = from, target = into, kind = "keyword"} in
let long = fun from into => {source = from, target = into, kind = "long"} in
let flag = fun from into => {source = from, target = into, kind = "boolean"} in
let identity = fun raw target extended => [
  key "%{raw}.uid" "%{target}.uid",
  long "%{raw}.uid_numeric" "%{target}.numeric_uid",
  key "%{raw}.name" "%{target}.name",
] @ extended in
let reported_members = [
  key "app_name" "legacy_client_name",
  key "app_uid" "legacy_client_uid",
  key "invoked_by" "reported_invoker",
  key "session.uid" "session.reported_uid",
  key "session.uid_alt" "session.reported_alternate_uid",
  key "session.uuid" "session.reported_uuid",
  key "session.credential_uid" "session.reported_credential_uid",
  long "session.count" "session.identical_count",
]
  @ identity "user" "reported_user" [
    key "user.uid_alt" "reported_user.alternate_uid",
    key "user.domain" "reported_user.domain",
    key "user.full_name" "reported_user.full_name",
    key "user.display_name" "reported_user.display_name",
    key "user.email_addr" "reported_user.email",
    flag "user.has_mfa" "reported_user.mfa_device_assigned",
  ]
  @ identity "process" "reported_process" [
    long "process.pid" "reported_process.pid",
    key "process.cpid" "reported_process.cpid",
    key "process.cmd_line" "reported_process.command_line",
    key "process.path" "reported_process.path",
    key "process.working_directory" "reported_process.working_directory",
  ]
  @ identity "iam_role" "reported_iam_role" [
    key "iam_role.uid_alt" "reported_iam_role.alternate_uid",
  ]
in
let account_codes = std.array.generate (fun i => i) 20 @ [99] in
let account_text = ["name", "type", "uid"] in
let account_flags = ["is_disabled", "is_locked", "is_on_premises_sync_enabled"] in
let account_schema = {
  cardinality = "scalar",
  any_of = [["name"], ["uid"]],
  fields = std.record.from_array (std.array.map (fun leaf => {
    field = leaf, value = {cardinality = "scalar"},
  }) (account_text @ account_flags @ ["uid_numeric"])) & {
    labels = {cardinality = "array"},
    type_id = {cardinality = "scalar", allowed_values = account_codes},
  },
} in
let account_member = fun field_kind field => {
  source = "user.account.%{field}", target = "reported_user.account.%{field}",
  kind = field_kind,
} in
let account_members =
  std.array.map (account_member "keyword") account_text
  @ std.array.map (account_member "boolean") account_flags
  @ [account_member "long" "uid_numeric", account_member "long" "type_id", account_member "keyword" "labels"]
in
let dates = [
  {source_millis = "session.created_time", source_datetime = "session.created_time_dt", target = "session.created_at"},
  {source_millis = "session.expiration_time", source_datetime = "session.expiration_time_dt", target = "session.expires_at"},
] in
let replace = fun name value record =>
  (if std.record.has_field name record then std.record.remove name record else record)
  & {"%{name}" = value}
in
let members = fun prefix =>
  let marker = "%{prefix}." in
  std.record.from_array (std.array.map (fun member =>
    let leaf = std.string.replace marker "" member.target in
    {
      field = leaf,
      value = {cardinality = "scalar"}
        & (if std.array.elem leaf ["reported_uuid","cpid"] then {lexical = "uuid"}
           else if leaf == "email" then {lexical = "ocsf_email"}
           else if leaf == "identical_count" then {minimum = 0}
           else {}),
    }
  ) (std.array.filter (fun member => std.array.at 0 (std.string.split "." member.target) == prefix) reported_members))
in
let reported = fun prefix =>
  let observed = members prefix
    & (if prefix == "reported_user" then {account = account_schema} else {}) in
  {
    cardinality = "scalar",
    fields = observed,
    any_of = std.array.map (fun name => [name])
      (std.array.filter (fun name => name != "numeric_uid") (std.record.fields observed)),
    dependent_any_of.numeric_uid = [["uid"]],
  }
in
let selectors = ["reported_user","reported_process","reported_iam_role"] in
let legacy_text = ["legacy_client_name","legacy_client_uid","reported_invoker"] in
let shared = std.record.from_array (std.array.map (fun name => {
  field = name, value = reported name,
}) selectors) in
let lexical = std.record.from_array (std.array.map (fun name => {
  field = name, value = {cardinality = "scalar"},
}) legacy_text) in
let native = fun previous =>
  let body = previous.schema in
  let actor = body.fields."%{owner}" in
  let session = actor.fields.session in
  let extended_session = session
    |> replace "fields" (session.fields & members "session")
    |> replace "not_together" (session.not_together @ [
      ["reported_uid","uid_ref"], ["reported_alternate_uid","uid_alt_ref"],
      ["reported_uuid","uuid_ref"], ["reported_credential_uid","credential_uid_ref"],
      ["reported_credential_uid","credential_ref"], ["identical_count","identical_count_decimal"],
    ])
  in
  let actor_fields = (replace "session" extended_session actor.fields) & shared & lexical in
  let pairs = std.array.filter (fun pair =>
    std.array.all (fun name => std.record.has_field name actor_fields) pair
  ) [
    ["reported_user","user"], ["reported_process","process_ref"], ["reported_process","process_source_ref"],
    ["reported_iam_role","iam_role_ref"], ["reported_iam_role","iam_role_source_ref"],
    ["reported_invoker","invoked_by_ref"], ["legacy_client_name","app_name_ref"], ["legacy_client_uid","app_uid_ref"],
    ["legacy_client_name","legacy_primary_application"], ["legacy_client_uid","legacy_primary_application"],
  ] in
  let extended_actor = actor
    |> replace "fields" actor_fields
    |> replace "any_of" (actor.any_of @ std.array.map (fun name => [name]) (selectors @ legacy_text))
    |> replace "not_together" (actor.not_together @ pairs)
  in
  replace "schema" (replace "fields" (replace owner extended_actor body.fields) body) previous
in
let projection = fun declaration =>
  let group = declaration.fresh_records in
  let records = group.records in
  let placements = fun kind => std.array.map (std.record.remove "kind")
    (std.array.filter (fun member => member.kind == kind) reported_members) in
  let account = fun kind => std.array.map (fun member =>
    let rule = std.record.remove "kind" member in
    rule & (if member.source == "user.account.labels" then {source_encoding = {kind = "text_array"}}
            else if member.source == "user.account.type_id" then {enum_codes = account_codes}
            else {})
  ) (std.array.filter (fun member => member.kind == kind) account_members) in
  let expanded = records
    |> replace "fields" (records.fields @ placements "keyword" @ account "keyword")
    |> replace "booleans" (records.booleans @ placements "boolean" @ account "boolean")
    |> replace "integers" (placements "long" @ account "long")
    |> replace "date_pairs" dates
  in
  let changed = group
    |> replace "records" expanded
    |> replace "meaning" "Preserve the required Network File Actor and reported identities, session facts and original client application roles. Keep typed source observations separate from independently associated native principals. Report unsupported members by source occurrence."
  in replace "fresh_records" changed declaration
in
{
  extend_native = native,
  extend_projection = projection,
  object = {
    name = "network_file_reported_actor_fields",
    instantiated_as = "network_file_reported_actor",
    roles = ["target"],
    state_graph = false,
    fields = std.array.map (fun member => {
      path = "%{owner}.%{member.target}", type = member.kind,
    }) (reported_members @ account_members),
  },
}
