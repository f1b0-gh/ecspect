# Joint value carriers and ordered references preserve each source address role.
# Message identity is an original-context precondition, never generated here.
let base = import "email_activity_header_text.ncl" in {
  format_version = 1,
  id = "ocsf.email_activity.addresses",
  source = base.source,
  routes = base.routes,
  rules = [],
  reference_value_groups = [{
    id = "email_addresses",
    meaning = "Preserve eleven distinct source email address roles in one identified message, with exact ordered role references and shared native carriers. No mailbox parsing or source-wide conformance claim.",
    source_path = "email",
    source_object = "email",
    source_identity = "message_uid",
    anchor = "ecspect.target.email_source",
    identity_link = {"binding"="email_source_message_uid_ref","reference"="message_uid_ref","owner"="email","field"="message_id"},
    members = [
      {"source"="from","source_encoding"="scalar","target_field"="from.address","target_encoding"="array","reference"="from_ref","binding"="email_source_from"},
      {"source"="from_list","source_encoding"="array","target_field"="from.address","target_encoding"="array","reference"="from_list_refs","binding"="email_source_from_list_refs"},
      {"source"="to","source_encoding"="array","target_field"="to.address","target_encoding"="array","reference"="to_refs","binding"="email_source_to"},
      {"source"="cc","source_encoding"="array","target_field"="cc.address","target_encoding"="array","reference"="cc_refs","binding"="email_source_cc_refs"},
      {"source"="bcc","source_encoding"="array","target_field"="bcc.address","target_encoding"="array","reference"="bcc_refs","binding"="email_source_bcc_refs"},
      {"source"="reply_to","source_encoding"="scalar","target_field"="reply_to.address","target_encoding"="array","reference"="reply_to_ref","binding"="email_source_reply_to_ref"},
      {"source"="reply_to_list","source_encoding"="array","target_field"="reply_to.address","target_encoding"="array","reference"="reply_to_list_refs","binding"="email_source_reply_to_list_refs"},
      {"source"="sender","source_encoding"="scalar","target_field"="sender.address","target_encoding"="scalar","reference"="sender_ref","binding"="email_source_sender_ref"},
      {"source"="delivered_to","source_encoding"="scalar","target_field"="to.address","target_encoding"="array","reference"="delivered_to_ref","binding"="email_source_delivered_to_ref"},
      {"source"="delivered_to_list","source_encoding"="array","target_field"="to.address","target_encoding"="array","reference"="delivered_to_list_refs","binding"="email_source_delivered_to_list_refs"},
      {"source"="smtp_to","source_encoding"="array","target_field"="to.address","target_encoding"="array","reference"="smtp_to_refs","binding"="email_source_smtp_to_refs"},
    ],
    memberships = [{"member"="from","collection"="from_list"}],
  }],
}
