# Reuse the qualified IdP identity guards, activity routes and owner text rule.
# Select by authored identity rather than array position; SCIM remains unchanged.
let seed = import "./cloud_resources_inventory_scim_text.ncl" in
let protocol = std.array.filter (fun rule => rule.association_id == "protocol_name") seed.rules in
{
  format_version = seed.format_version,
  id = "ocsf.cloud_resources_inventory_info.sso_text",
  source = seed.source,
  routes = seed.routes,
  rules = std.array.map (fun rule =>
    (std.record.remove "source_descend"
      (std.record.remove "source_object"
        (std.record.remove "reference_route"
          (std.record.remove "meaning" rule)))) & {
      source_descend = ["sso"],
      source_object = "sso",
      reference_route = (std.record.remove "links" rule.reference_route) & {
        links = [{
          binding = "inventory_idp_sso_ref",
          reference = "sso_ref",
          owner = "event.ecspect.identity_configuration",
          scope = ["context", "sso"],
        }],
      },
      meaning = "Preserve the producer-reported SSO protocol_name verbatim in the explicitly referenced SSO configuration. Require at least one IdP UID/name and exact agreement of all supplied identities. Preserve case, whitespace and empty text; do not infer auth_protocol, authentication success or session activity. Never infer ownership from array position, matching protocol text or a neighboring SCIM configuration. Missing text stays absent; null, non-text, conflicting context and invalid references refuse the whole candidate. Unknown/Other activities retain an explicit normalization gap. Conditional partial projection only.",
    }
  ) protocol,
}
