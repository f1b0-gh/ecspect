let seed = import "incident_finding_traits_uid_pair.ncl" in {
  format_version = 1,
  id = "ocsf.incident_finding.description",
  source = seed.source,
  routes = seed.routes,
  rules = [{
    operation = "identity_string",
    source_field = "desc",
    target_path = "ecspect.target.finding.description",
    target_kind = "wildcard",
    target_object = "objects/extensions/finding_metadata",
    meaning = "Preserve the short description of the incident exactly as supplied, under explicit incident identity and source-family guards for known and unknown activities. This is the incident summary, distinct from the original message, event reason, source-level comment and contextual notes. Preserve case, whitespace, Unicode, empty and long text; recommended presence does not manufacture a missing description. Absence stays absent, null and nontext values are refused, and a conflicting target refuses atomically. No activity, outcome, note metadata or complete source-event compliance is inferred.",
  }],
}
