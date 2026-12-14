# Explicit required actor selection; validate the containing schema and exact observation references.
{
  "name" = "data_actor_context",
  "requirements" = {
    "format_version" = 1,
    "domain" = "data",
  },
} & {schema = import "../../../library/profiles/actor-context.ncl"}
