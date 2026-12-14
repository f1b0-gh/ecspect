# Explicit required actor selection; validate the containing schema and exact observation references.
{
  "name" = "messaging_actor_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "messaging",
  },
} & {schema = import "../../../library/profiles/actor-context.ncl"}
