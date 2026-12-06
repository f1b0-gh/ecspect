let donor = import "reported-legacy-finding-root.ncl" in
{
  format_version = donor.format_version,
  id = "ocsf.security_finding.reported_finding_product",
  source = donor.source,
  routes = std.array.map (fun route => route & {context = [
    {path = "entity.sub_type", predicate = "text_equals", value = "security_finding"},
  ]}) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_finding_product",
    meaning = "Attach the reported legacy Finding product to the existing native Finding only after its UID agrees exactly. Keep the product distinct from the observer and preserve the original source paths.",
    records = {reported_finding_product = "finding"},
  },
}
