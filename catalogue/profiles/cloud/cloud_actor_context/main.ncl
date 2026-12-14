# Explicit required actor selection; validate the containing schema and exact observation references.
{
  "name" = "cloud_actor_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "cloud",
  },
} & {schema = import "../../../library/profiles/actor-context.ncl"}
