(
{
  name = "original_event_size",
  classes = ["authentication", "session", "account_change", "entitlement_change", "managed_entity", "group_change", "credential_change", "authorization"],
  requirements = { format_version = 1, domain = "identity" },
  schema = { format_version = 1,
    fields = import "../../../library/original-event-size-fields.ncl",
  },
}
) & { schema = import "../../../library/original-event-unmapped.ncl" }
