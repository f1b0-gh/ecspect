# Explicit required actor selection; validate the containing schema and exact observation references.
{
  "name" = "identity_actor_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "identity",
  },
} & {schema = import "../../../library/profiles/actor-context.ncl"}
