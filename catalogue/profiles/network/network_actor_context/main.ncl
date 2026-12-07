# Explicit required actor selection; validate the containing schema and exact observation references.
{
  "name" = "network_actor_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "network",
  },
} & {schema = import "../../../library/profiles/actor-context.ncl"}
