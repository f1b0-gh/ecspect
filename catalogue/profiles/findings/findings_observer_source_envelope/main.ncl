# Explicit source selection; validate the containing event schema and links.
# The reporting product is independently qualified as observer; log.level is the original source textual severity.
{
  "name" = "findings_observer_source_envelope",
  "requirements" = {
    "format_version" = 1,
    "domain" = "findings",
  },
} & {schema = import "../../../library/profiles/observer-source-envelope.ncl"}
