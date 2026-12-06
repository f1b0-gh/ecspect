# Explicit selectable source-context constraints; validate the containing record separately.
{
  "name" = "data_cloud_environment",
  "requirements" = {
    "format_version" = 1,
    "domain" = "data",
  },
} & {schema = import "../../../library/profiles/cloud-environment.ncl"}
