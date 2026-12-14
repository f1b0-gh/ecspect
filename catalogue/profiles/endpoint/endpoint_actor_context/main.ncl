# Explicit required actor selection; validate the containing schema and exact observation references.
{
  "name" = "endpoint_actor_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "endpoint",
  },
} & {schema = import "../../../library/profiles/actor-context.ncl"}
