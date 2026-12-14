# Explicit selectable source-context constraints; validate the containing record separately.
{
  "name" = "identity_cloud_environment",
  "requirements" = {
    "format_version" = 1,
    "domain" = "identity",
  },
} & {schema = import "../../../library/profiles/cloud-environment.ncl"}
