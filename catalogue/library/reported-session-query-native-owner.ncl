let scalar = {cardinality = "scalar"} in
let source_identifiers = {
  reported_uid = scalar,
  reported_uid_alt = scalar,
  reported_uuid = scalar & {lexical = "uuid"},
  reported_credential_uid = scalar,
} in
let source_dates = {
  created_time_millis = scalar,
  expiration_time_millis = scalar,
  created_time_dt_text = scalar & {lexical = "ocsf_datetime"},
  expiration_time_dt_text = scalar & {lexical = "ocsf_datetime"},
} in
let add = fun extra owner =>
  (std.record.remove "fields" owner) & {fields = owner.fields & source_identifiers & extra}
in
{
  inventory = fun schema =>
    let path = "ecspect.target.session" in
    (std.record.remove "fields" schema) & {
      fields = (std.record.remove path schema.fields) & {
        "%{path}" = add source_dates schema.fields."%{path}",
      },
    },
  reserved = fun schema =>
    let path = "ecspect.target" in
    let target_owner = schema.fields."%{path}" in
    (std.record.remove "fields" schema) & {
      fields = (std.record.remove path schema.fields) & {
        "%{path}" = (std.record.remove "fields" target_owner) & {
          fields = (std.record.remove "session" target_owner.fields) & {
            session = add {} target_owner.fields.session,
          },
        },
      },
    },
}
