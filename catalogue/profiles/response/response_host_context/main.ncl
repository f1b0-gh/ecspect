# Optional pinned host-profile selection; compose with the containing source requirements and links.
{
  "name" = "response_host_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "response",
  },
} & {schema = import "../../../library/profiles/host-context.ncl"}
