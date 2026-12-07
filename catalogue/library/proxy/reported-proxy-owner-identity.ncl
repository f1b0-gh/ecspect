# Reported Proxy owners use the native User shape and the exact relay identity pool.
let owner_root = "event.ecspect.user_source_observation" in
let relay_ref = "ecspect.proxy.owner_user_ref" in
let role = "reported_proxy_owner" in
let to_relay = {root = "related", variant = "proxy_address"} in
let prior_forward = "source_user_parent_proxy_owner" in
let identifier_fields = ["uid_ref", "name_ref", "alternate_uid_ref", "numeric_uid_ref", "full_name_ref", "display_name_ref", "email_ref"] in
let identifiers = fun references =>
  std.array.fold_left (fun built member =>
    let original = std.record.get "source_process_user_observed_identifiers_%{member}" references in
    built & {"reported_proxy_owner_%{member}" = {
      source = original.source & {variant = role},
      target = original.target & {variant = "proxy_address"},
      within = {kind = "source_ancestor_reference", depth = 0, field = "parent_ref", target_field = "user"},
    }}) {} identifier_fields in
{
  schema = fun schema =>
    let observations = std.record.get owner_root schema.fields in
    let original_variant = observations.variant in
    let old_references = schema.record_references in
    let forward = std.record.get prior_forward old_references in
    let expanded_forward = (std.record.remove "target" forward) & {
      target = (std.record.remove "variant" forward.target) & {variant = {cases = ["proxy_owner", role]}},
    } in
    (std.record.remove "fields" (std.record.remove "record_references" schema)) & {
      fields = (std.record.remove owner_root schema.fields) & {
        "%{owner_root}" = (std.record.remove "variant" observations) & {
          variant = (std.record.remove "cases" original_variant) & {
            cases = original_variant.cases & {"%{role}" = original_variant.cases.proxy_owner},
          },
        },
      },
      record_references = (std.record.remove prior_forward old_references) & identifiers old_references & {
        "%{prior_forward}" = expanded_forward,
        reported_proxy_owner_parent = {
          source = {root = owner_root, variant = role, descend = [{field = "parent_ref"}]},
          target = to_relay,
          within = {kind = "target_reference", field = relay_ref},
        },
      },
    },
  authority = fun definition =>
    (std.record.remove "fields" definition) & {
      fields = std.array.map (fun field =>
        if field.path == "%{owner_root}.context" then
          (std.record.remove "allowed_values" field) & {allowed_values = field.allowed_values @ [role]}
        else field) definition.fields,
    },
}
