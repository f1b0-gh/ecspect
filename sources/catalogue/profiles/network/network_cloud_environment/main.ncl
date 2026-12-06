# Explicit selectable source-context constraints; validate the containing record separately.
{
  "name" = "network_cloud_environment",
  "requirements" = {
    "format_version" = 1,
    "domain" = "network",
  },
} & {schema = import "../../../library/profiles/cloud-environment.ncl"}
