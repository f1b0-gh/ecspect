# Explicit selectable source-context constraints; validate the containing record separately.
{
  "name" = "endpoint_cloud_environment",
  "requirements" = {
    "format_version" = 1,
    "domain" = "endpoint",
  },
} & {schema = import "../../../library/profiles/cloud-environment.ncl"}
