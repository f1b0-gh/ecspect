# Explicit required actor selection; validate the containing schema and exact observation references.
{
  "name" = "response_actor_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "response",
  },
} & {schema = import "../../../library/profiles/actor-context.ncl"}
