# Explicit selectable source-context constraints; validate the containing record separately.
{
  "name" = "messaging_cloud_environment",
  "requirements" = {
    "format_version" = 1,
    "domain" = "messaging",
  },
} & {schema = import "../../../library/profiles/cloud-environment.ncl"}
