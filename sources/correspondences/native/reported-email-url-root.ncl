let donor = import "email_url_activity_count.ncl" in
{
  format_version = 1,
  id = "ocsf.email_url_activity.reported_url",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/email_url_activity_source_roots",
    } else route & {
      target.profiles | force = ["profiles/messaging/email_url_source_context"],
    }
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_email_url",
    meaning = "Construct the URL reported in the email content and link it to the independent source message context. Preserve supplied URL components as text. A reported path never becomes a full URL.",
    records = {
      source_path = ["url"],
      source_object = "url",
      target_collection = "url",
      target_shape = "scalar",
      require_source = true,
      source_reference_witness = {
        source = "email_uid",
        reference = "ecspect.target.email_source.email_uid_ref",
        targets = [
          {binding = "email_source_uid_rfc_message", target = "email.message_id"},
          {binding = "email_source_uid_hop_local", target = "email.local_id"},
          {binding = "email_source_uid_primary_email", target = "entity.id"},
          {binding = "email_source_uid_primary_owns", target = "entity.relationships.owns.entity.id"},
          {binding = "email_source_uid_primary_administers", target = "entity.relationships.administers.entity.id"},
          {binding = "email_source_uid_primary_depends_on", target = "entity.relationships.depends_on.entity.id"},
          {binding = "email_source_uid_primary_supervises", target = "entity.relationships.supervises.entity.id"},
        ],
      },
      scope = ["ecspect.context.role", "source_url"],
      root_reference = {
        binding = "email_source_url_ref",
        field = "ecspect.target.email_source.url_ref",
      },
      fields = [
        {source = "url_string", target = "full"},
        {source = "path", target = "path"},
        {source = "hostname", target = "domain"},
        {source = "subdomain", target = "subdomain"},
        {source = "query_string", target = "query"},
        {source = "scheme", target = "scheme"},
      ],
      linked_records = [],
    },
  },
}
