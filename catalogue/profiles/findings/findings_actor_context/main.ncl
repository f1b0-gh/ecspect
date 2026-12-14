# Explicit required actor selection; validate the containing schema and exact observation references.
{
  "name" = "findings_actor_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "findings",
  },
} & {schema = import "../../../library/profiles/actor-context.ncl"}
