# Explicit source selection; validate the containing event schema and links.
# The reporting product is independently qualified as observer; log.level is the original source textual severity.
{
  "name" = "messaging_observer_source_envelope",
  "requirements" = {
    "format_version" = 1,
    "domain" = "messaging",
  },
} & {schema = import "../../../library/profiles/observer-source-envelope.ncl"}
