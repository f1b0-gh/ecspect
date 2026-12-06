# Explicit selectable source-context constraints; validate the containing record separately.
{
  "name" = "findings_cloud_environment",
  "requirements" = {
    "format_version" = 1,
    "domain" = "findings",
  },
} & {schema = import "../../../library/profiles/cloud-environment.ncl"}
