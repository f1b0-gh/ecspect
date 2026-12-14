# Admit the exact source PID when it cannot be projected as an ECS long.
let field = "ecspect.identity.pid_decimal" in
let get = fun record => fun key => if std.record.has_field key record then record."%{key}" else [] in
let drop = fun key => fun record => if std.record.has_field key record then std.record.remove key record else record in
{
  metadata = fun object =>
    let declared_fields = object.fields in
    (std.record.remove "fields" object) & {
      fields = declared_fields @ [{
        path = "process.parent.%{field}",
        type = "keyword",
        description = "Exact signed decimal text for a direct parent PID outside the ECS long range.",
      }],
    },
  parent = fun owner =>
    let previous_fields = owner.fields in
    let previous_exclusions = get owner "not_together" in
    let identity = if std.record.has_field "any_of" owner then {any_of = owner.any_of @ [[field]]} else {} in
    (drop "any_of" (drop "not_together" (std.record.remove "fields" owner))) & {
      fields = previous_fields & {"%{field}" = {cardinality = "scalar", lexical = "integer_decimal", max_length = 32766}},
      not_together = previous_exclusions @ [["pid", field]],
    } & identity,
}
