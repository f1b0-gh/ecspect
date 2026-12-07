let build = import "dns-zone-route.ncl" in
build "zone_name" [] [{
  operation = "identity_string",
  source_field = "dns_zone", target_path = "dns.question.name",
  meaning = "OCSF 4015 identifies the zone apex as the QNAME in every transfer and NOTIFY message. Copy the reported name exactly, retaining letter case and the final root dot. This does not derive a registered domain, response owner, transfer type or answer from it.",
}]
