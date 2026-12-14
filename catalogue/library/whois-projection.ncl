# Reuse the qualified WHOIS members and roles; no copied ECS field definitions.
fun existing =>
let targets = (import "catalogue/discovery-bodies/osint_inventory/action-targets.ncl").fields."entity.target" in
let indicators = import "catalogue/discovery-bodies/osint_inventory/indicators.ncl" in
{
  fields = {
    # Every fresh OSINT root can report its source attribute, including findings.
    "threat.indicator" = {
      fields."ecspect.indicator" = {
        cardinality = "scalar",
        fields.source_attribute = indicators.fields."threat.indicator".fields."ecspect.indicator".fields.source_attribute,
      },
    },
    "entity.target" = {
      fields = {
        "ecspect.whois" = targets.fields."ecspect.whois",
        "ecspect.domain_contact" = targets.fields."ecspect.domain_contact",
        "ecspect.location" = {
          cardinality = "scalar",
          fields = {
            partial_coordinates = targets.fields."ecspect.location".fields.partial_coordinates,
            provider = targets.fields."ecspect.location".fields.provider,
            isp_name = targets.fields."ecspect.location".fields.isp_name,
            is_on_premises = targets.fields."ecspect.location".fields.is_on_premises,
            geohash = targets.fields."ecspect.location".fields.geohash,
          },
        },
      },
      dependent_any_of = {
        "ecspect.whois" = targets.dependent_any_of."ecspect.whois",
        "ecspect.domain_contact" = targets.dependent_any_of."ecspect.domain_contact",
      },
      # Preserve the existing discriminator and every case constraint; add
      # ownership exclusions directly, since duplicate selectors are invalid.
      variant | force = existing.variant & {
        cases | force = std.record.map (fun role body =>
          let prior = if std.record.has_field "forbidden" body then body.forbidden else [] in
          let extra_forbidden = if role == "whois" then ["ecspect.domain_contact"]
            else if role == "domain_contact" then ["ecspect.whois"]
            else ["ecspect.whois", "ecspect.domain_contact"] in
          body & {forbidden | force = prior @ (std.array.filter (fun path => !(std.array.elem path prior)) extra_forbidden)}
        ) (existing.variant.cases & {
          whois = targets.variant.cases.whois,
          domain_contact = targets.variant.cases.domain_contact,
        }),
      },
    },
    "ecspect.target.indicator_whois_link" = indicators.fields."ecspect.target.indicator_whois_link",
    "ecspect.target.whois_contact_link" = indicators.fields."ecspect.target.whois_contact_link",
  },
  record_links = {
    "ecspect.target.indicator_whois_link" = indicators.record_links."ecspect.target.indicator_whois_link",
    "ecspect.target.whois_contact_link" = indicators.record_links."ecspect.target.whois_contact_link",
  },
}
