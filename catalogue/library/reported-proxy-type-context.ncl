# Keep the producer's code, label and VLAN ID on the selected relay.
let prefix = "ecspect.proxy" in
let code = "%{prefix}.reported_type_code" in
let label = "%{prefix}.reported_type_label" in
let vlan = "%{prefix}.reported_vlan_uid" in
let texts = {
  "%{label}" = "Verbatim endpoint type wording reported for this proxy relay.",
  "%{vlan}" = "VLAN identifier reported for this proxy relay.",
} in
let scalar = {cardinality = "scalar"} in
let text_rules = std.record.map (fun _ _ => scalar & {min_length = 1}) texts in
{
  schema = fun schema =>
    let existing = schema.fields.related in
    let plain = existing.variant.untagged in
    let conditions = if std.record.has_field "dependent_values" existing
      then existing.dependent_values else [] in
    let retained = if std.record.has_field "dependent_values" existing
      then std.record.remove "dependent_values" existing else existing in
    (std.record.remove "fields" schema) & {
      fields = (std.record.remove "related" schema.fields) & {
        related = (std.record.remove "fields" (std.record.remove "variant" retained)) & {
          fields = existing.fields & text_rules & {
            "%{code}" = scalar & {allowed_values = [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,99]},
          },
          dependent_values = conditions @ [{field = code, equals = 99, any_of = [[label]]}],
          variant = (std.record.remove "untagged" existing.variant) & {
            untagged = (std.record.remove "forbidden" plain) & {
              forbidden = plain.forbidden @ [code, label, vlan],
            },
          },
        },
      },
    },
  authority = fun definition =>
    (std.record.remove "fields" definition) & {
      fields = definition.fields @ [{path = "related.%{code}", type = "long",
        description = "Original OCSF endpoint type code reported for this proxy relay."}]
        @ std.array.map (fun leaf => {
          path = "related.%{leaf}", type = "keyword",
          description = std.record.get leaf texts,
        }) (std.record.fields texts),
    },
}
