let base = import "email_activity_header_text.ncl" in
let seed = std.array.at 0 base.rules in {
  format_version = base.format_version,
  id = "ocsf.email_activity.mailbox_text_arrays",
  source = base.source,
  routes = base.routes,
  rules = std.array.map (fun member => seed & {
    association_id | force = "email_%{member}",
    source_value_field | force = member,
    target_path | force = "ecspect.target.email_source.%{member}",
    source_encoding = {kind="text_array"},
    target_encoding | force = "array",
    reference_route | force = seed.reference_route & {owner_field | force = member},
    meaning | force = "Preserve the ordered email.%{member} display-text list exactly, including duplicates, empty strings and an empty list. This is not address parsing. Missing stays absent; null, non-text members, nested arrays, target conflicts and wrong message identity refuse atomically. Require independent Message-ID agreement and sender-or-recipient presence. No sorting, deduplication, concatenation or complete-source conformance is claimed.",
  }) ["to_mailboxes","cc_mailboxes","bcc_mailboxes","reply_to_mailboxes"],
}
