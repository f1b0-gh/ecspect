# Optional pinned host-profile selection; compose with the containing source requirements and links.
{
  "name" = "identity_host_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "identity",
  },
} & {schema = import "../../../library/profiles/host-context.ncl"}
