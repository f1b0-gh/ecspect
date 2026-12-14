let protocols = std.array.generate (fun i => i) 13 @ [99] in
let codes = {
  "idp.state_id" = [0,1,2,3,4,99],
  "idp.fingerprint.algorithm_id" = std.array.generate (fun i => i) 21 @ [99],
  "idp.fingerprint.encoding_id" = [0,1,2,3,99],
  "idp.fingerprint.serialization_id" = std.array.generate (fun i => i) 9 @ [99],
  "idp.scim.auth_protocol_id" = protocols,
  "idp.scim.state_id" = [0,1,2,3,4,99],
  "idp.sso.auth_protocol_id" = protocols,
} in
let signed = ["process.pid", "session.count", "idp.scim.rate_limit",
              "idp.sso.duration_mins", "idp.sso.idle_timeout"] in
let domain = fun rule =>
  if std.record.has_field rule.source codes
    then rule & {enum_codes = codes."%{rule.source}"}
  else if std.array.elem rule.source signed
    then rule & {integer_t = true}
  else rule
in
fun declaration =>
  let group = declaration.fresh_records in
  let records = group.records in
  declaration & {fresh_records.records.integers | force = std.array.map domain records.integers}
