# Do not merge a source-level annotation into a contextual note occurrence.
fun seed declaration_id => {
  format_version = 1,
  id = declaration_id,
  source = seed.source,
  routes = seed.routes,
  rules = [{
    operation = "identity_string",
    source_field = "comment",
    target_path = "event.ecspect.finding_context.comment",
    target_kind = "wildcard",
    target_object = "objects/extensions/finding_source_context",
    meaning = "Preserve the source-level user annotation of the finding, or the additional user details for updating or closing an incident, exactly as supplied. The source comment is deprecated since OCSF 1.9.0 in favor of notes, but remains a distinct scalar source fact. Do not merge it into notes, infer a note UID, owner or timestamp, or replace event reason, original payload, action, outcome or lifecycle. Preserve case, whitespace, Unicode and empty text; absence stays absent and null or nontext values are refused. Full source-event compliance remains separate from this projection.",
  }],
}
