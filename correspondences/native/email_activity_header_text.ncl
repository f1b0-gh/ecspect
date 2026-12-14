# Source presence and message identity are independent requirements.
let seed = import "email_activity_event_time.ncl" in
let field = fun member kind => {
  operation = "object_text",
  association_id = "email_%{member}",
  source_field = "email", source_descend = [], source_object = "email",
  source_value_field = member,
  target_path = "ecspect.target.email_source.%{member}",
  target_object = "objects/extensions/email_source_context",
  target_kind = kind, target_encoding = "scalar", target_validation = "supplied_context",
  witnesses = [],
  reference_route = {
    source_identity = "selected_object_with_presence",
    anchor = "ecspect.target.email_source", links = [], owner_field = member,
    identity = [{source_field = "message_uid", links = [{
      binding = "email_source_message_uid_ref", reference = "message_uid_ref",
      owner = "email", field = "message_id",
    }]}],
  },
  meaning = "Preserve email.%{member} exactly inside the explicitly associated message context. Mailbox display text is not a parsed address; the raw header remains verbatim, including folding and line endings. SMTP envelope sender and Return-Path remain separate source facts, not inferred from From or Sender. Require the pinned email object's sender-or-recipient presence independently of a supplied nonblank RFC Message-ID and its exact agreement with the context reference. Sender or recipient equality alone never proves message identity. Missing projected text stays absent; null, conflicting target, invalid destination, wrong message reference or missing identity refuse atomically. This conditional projection does not convert address arrays or certify full source-event conformance.",
} in {
  format_version = 1,
  id = "ocsf.email_activity.header_text",
  source = seed.source,
  routes = std.array.map (fun route => {
    source_activities = route.source_activities,
    context = [{path="ecspect.target.email_source.source_class",predicate="text_equals",value="message"}],
    target = if route.target.kind == "event" then {
      kind = "event", definition = "events/messaging/email", activity = route.target.activity,
      profiles = ["profiles/messaging/email_source_context"],
    } else {kind="record",definition="records/email_activity_source_roots"},
  }) seed.routes,
  rules = [field "from_mailbox" "keyword", field "sender_mailbox" "keyword",
    field "raw_header" "wildcard", field "smtp_from" "keyword", field "return_path" "keyword"],
}
