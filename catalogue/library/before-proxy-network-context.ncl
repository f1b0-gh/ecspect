# Candidate overlay for a reported relay with no pre-existing native host or service.
let related = "related" in
let entity = "entity.target" in
let proxy = "ecspect.proxy" in
let context = "ecspect.context" in
let parent = "%{context}.proxy_parent_ref" in
let numeric = "%{context}.proxy_uid_numeric_decimal" in
let scalar = {cardinality = "scalar"} in
let required = scalar & {required = true} in
let decimal = scalar & {lexical = "long_decimal"} in
let slots = {
  endpoint = {fields = {id = required, "%{numeric}" = decimal}, forbidden = ["name"]},
  service = {fields = {name = required}, forbidden = ["id", numeric]},
  instance = {fields = {id = required}, forbidden = ["name", numeric]},
  interface = {fields = {id = scalar, name = scalar}, any_of = [["id"], ["name"]], forbidden = [numeric]},
} in
let role = fun name => "proxy_reported_%{name}" in
let link = fun name => "%{proxy}.reported_%{name}_ref" in
let merge_each = fun make =>
  std.array.fold_left (fun merged name => merged & (make name)) {} (std.record.fields slots) in
let updated_fields = fun owner => fun additions =>
  (std.record.remove "fields" owner) & {fields = owner.fields & additions} in
let updated_cases = fun owner => fun additions =>
  (std.record.remove "variant" owner) & {variant =
    (std.record.remove "cases" owner.variant) & {cases = owner.variant.cases & additions},
  } in
let relay = {root = related, variant = "proxy_address"} in
{
  schema = fun schema =>
    let entities = std.record.get entity schema.fields in
    let records = std.record.get related schema.fields in
    let case = records.variant.cases.proxy_address in
    let link_fields = merge_each (fun name => {"%{link name}" = scalar}) in
    let identity_only = {fields = link_fields,
      any_of = std.array.map (fun name => [link name]) (std.record.fields slots),
      forbidden = ["hosts", "ip"]} in
    let layouts = {
      reported_identity = identity_only,
      reported_identity_intermediates = {
        fields = link_fields & {ip = {cardinality = "array", required = true}},
        any_of = identity_only.any_of,
        forbidden = ["hosts"],
      },
    } in
    let new_case = updated_cases case layouts in
    let layout_values = std.array.map (fun variant =>
      if variant.field == "%{proxy}.layout" then
        let address = variant.cases.address in
        (std.record.remove "cases" variant) & {
          cases = variant.cases & {reported_identity = address, reported_identity_intermediates = address},
        }
      else variant) records.value_variants in
    let new_records = (std.record.remove "value_variants" (updated_fields records link_fields)) &
      {value_variants = layout_values} in
    let new_entities = updated_fields entities {"%{parent}" = scalar, "%{numeric}" = decimal} in
    (std.record.remove "fields" (std.record.remove "record_references" schema)) & {
      fields = (std.record.remove related (std.record.remove entity schema.fields)) & {
        "%{related}" = (std.record.remove "variant" new_records) & {variant =
          (std.record.remove "cases" records.variant) & {cases = records.variant.cases & {
            proxy_address | force = new_case,
          }},
        },
        "%{entity}" = updated_cases new_entities (merge_each (fun name => {
          "%{role name}" = (std.record.get name slots) & {fields."%{parent}" = required},
        })),
      },
      record_references = schema.record_references & (merge_each (fun name =>
        let child = {root = entity, variant = role name} in {
          "proxy_reported_%{name}" = {
            source = relay & {descend = [{field = link name}]},
            target = child,
            within = {kind = "target_reference", field = parent},
          },
          "proxy_reported_%{name}_parent" = {
            source = child & {descend = [{field = parent}]},
            target = relay,
            within = {kind = "target_reference", field = link name},
          },
        })),
    },
  entity_authority = fun definition =>
    (std.record.remove "fields" definition) & {
      fields = (std.array.map (fun field =>
        if field.path == "%{entity}.%{context}.role" then
          (std.record.remove "allowed_values" field) &
            {allowed_values = field.allowed_values @ std.array.map role (std.record.fields slots)}
        else field) definition.fields) @ [
          {path = "%{entity}.%{parent}", type = "keyword",
            description = "Pointer to the exact proxy relay reporting this entity."},
          {path = "%{entity}.%{numeric}", type = "keyword",
            description = "Exact signed numeric counterpart to the reported proxy endpoint ID."},
        ],
    },
  related_authority = fun definition =>
    (std.record.remove "fields" definition) & {
      fields = (std.array.map (fun field =>
        if field.path == "%{related}.%{proxy}.layout" then
          (std.record.remove "allowed_values" field) &
            {allowed_values = field.allowed_values @ ["reported_identity", "reported_identity_intermediates"]}
        else field) definition.fields) @ (std.array.map (fun name => {
          path = "%{related}.%{link name}", type = "keyword",
          description = "Pointer to the %{name} identity reported for this proxy relay.",
        }) (std.record.fields slots)),
    },
}
