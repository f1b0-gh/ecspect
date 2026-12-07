# Explicit selectable source-context constraints; validate the containing record separately.
{
  "name" = "response_cloud_environment",
  "requirements" = {
    "format_version" = 1,
    "domain" = "response",
  },
} & {schema = import "../../../library/profiles/cloud-environment.ncl"}
