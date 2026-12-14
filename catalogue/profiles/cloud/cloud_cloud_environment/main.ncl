# Explicit selectable source-context constraints; validate the containing record separately.
{
  "name" = "cloud_cloud_environment",
  "requirements" = {
    "format_version" = 1,
    "domain" = "cloud",
  },
} & {schema = import "../../../library/profiles/cloud-environment.ncl"}
