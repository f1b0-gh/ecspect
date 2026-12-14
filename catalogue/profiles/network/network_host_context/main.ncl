# Optional pinned host-profile selection; compose with the containing source requirements and links.
{
  "name" = "network_host_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "network",
  },
} & {schema = import "../../../library/profiles/host-context.ncl"}
