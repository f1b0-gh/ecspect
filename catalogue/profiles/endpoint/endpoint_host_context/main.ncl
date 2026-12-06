# Optional pinned host-profile selection; compose with the containing source requirements and links.
{
  "name" = "endpoint_host_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "endpoint",
  },
} & {schema = import "../../../library/profiles/host-context.ncl"}
