# Formal pinned email_t domain. The display-name example is outside this domain.
let base = import "email_activity_header_text.ncl" in {
  format_version = 1,
  id = "ocsf.email_activity.from_mailboxes",
  source = base.source,
  routes = base.routes,
  rules = [{
    operation = "object_text", association_id = "email_from_mailboxes",
    source_field = "email", source_descend = [], source_object = "email",
    source_value_field = "from_mailboxes", source_encoding = {kind="text_array"},
    source_array_member = "from_mailbox",
    target_path = "email.ecspect.from_mailboxes.values",
    target_object = "objects/extensions/email_from_mailboxes", target_kind = "keyword",
    target_validation = "supplied_context", target_encoding = "array",
    target_wrapper_per_source = true,
    target_scope = {field="binding",value="mailbox_display"},
    witnesses = [{source_depth=0,source_field="message_uid",target_depth=1,target_field="message_id"}],
    meaning = "Preserve the ordered From mailbox list in its explicitly associated message. Enforce the pinned email_t/native lexical domain; a display-name example outside that domain refuses. When both source fields are supplied, require exact inclusion of from_mailbox. Missing list selects no wrapper, null refuses. Require source presence separately from nonblank Message-ID agreement. No source-wide conformance claim.",
  }],
}
