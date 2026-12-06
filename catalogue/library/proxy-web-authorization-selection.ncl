# Select a connection and a complete session only for the proxy relation.
let proxy = import "proxy-native-candidate.ncl" in
let finding = import "catalogue/finding-body/action-targets.ncl" in
let finding_cases = finding.fields."entity.target".variant.cases in
let replace_cases = fun schema selected_cases =>
  let target_shape = schema.fields."entity.target" in
  (std.record.remove "fields" schema) & {
    fields = (std.record.remove "entity.target" schema.fields) & {
      "entity.target" = (std.record.remove "variant" target_shape) & {
        variant = (std.record.remove "cases" target_shape.variant) & {cases = selected_cases},
      },
    },
  } in
fun schema =>
  let original_cases = schema.fields."entity.target".variant.cases in
  let original_session = original_cases.session in
  let proxy_session = (std.record.remove "fields" original_session) & {
    fields = (std.record.remove "id" original_session.fields) & {
      id = (std.record.remove "cardinality" original_session.fields.id) & {cardinality = "native"},
      "raw.uid_alt" = finding_cases.session.fields."raw.uid_alt",
    },
  } in
  let seed_cases = (std.record.remove "session" original_cases) & {
    connection = finding_cases.connection,
    session = proxy_session,
  } in
  let extended = proxy.extend (replace_cases schema seed_cases) in
  let extended_cases = extended.fields."entity.target".variant.cases in
  replace_cases extended ((std.record.remove "session" (std.record.remove "connection" extended_cases))
    & {session = original_session})
