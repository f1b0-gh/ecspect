# Additional WHOIS owners are enrichment, never an action's required subject.
# Walk schema conditions only; preserve presence selectors and all old role rules.
let extra_roles = ["whois", "domain_contact"] in
let allow_role_values = fun rule =>
  if std.record.has_field "allowed_values" rule && std.array.length rule.allowed_values > 0
  then rule & {allowed_values | force = rule.allowed_values @
    (std.array.filter (fun role => !(std.array.elem role rule.allowed_values)) extra_roles)}
  else rule
in
let allow_target = fun rule =>
  std.record.map (fun section value =>
    if section == "fields" then
      std.record.map (fun field spec =>
        if field == "ecspect.context.role" then allow_role_values spec else spec
      ) value
    else if section == "variant" && value.field == "ecspect.context.role" then
      value & {cases | force = value.cases & {whois = {}, domain_contact = {}}}
    else value
  ) rule
in
let rec body = fun schema =>
  std.record.map (fun section value =>
    if section == "fields" then
      std.record.map (fun field spec =>
        if field == "entity.target" then allow_target spec else spec
      ) value
    else if section == "variant" then variant value
    else if section == "value_variants" then std.array.map variant value
    else if section == "if_present" then std.record.map (fun _ branch => body branch) value
    else value
  ) schema,
variant = fun selector =>
  std.record.map (fun section value =>
    if section == "cases" then std.record.map (fun _ branch => body branch) value
    else if section == "untagged" then body value
    else value
  ) selector
in body
